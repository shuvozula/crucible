//! Route-level tests for the tools registry (Settings → Tools).
//!
//! The invariant that matters: `d20261220_037` derives tool *instances* from
//! the instruction steps' own `required_tools` text — one per mentioning
//! center, each pointing at a tool-type asset — so every phrase the
//! instruction page renders as a bubble resolves to an instance assigned to
//! that step's center by exact asset name. One fat test per DB boot, house
//! style.

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod tools_api_tests {
    use super::*;
    use actix_web::{test, web, App};

    #[rstest]
    #[tokio::test]
    async fn test_tools_registry(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::tools::config)
                .configure(crucible_backend::api::work_instructions::config),
        )
        .await;

        // ── Both prefixes serve the `asset_name`-keyed registry ─────────────
        let mut rows: Vec<serde_json::Value> = Vec::new();
        for uri in ["/tools", "/api/tools"] {
            let resp =
                test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
            assert_eq!(resp.status(), 200, "{uri} must be reachable");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert_eq!(body["status"], "success");
            rows = body["data"].as_array().expect("data array").clone();
            assert!(!rows.is_empty(), "the d037 seed populates the registry");
        }
        let asset_names: Vec<String> = rows
            .iter()
            .map(|t| t["asset_name"].as_str().expect("asset_name").to_string())
            .collect();
        assert!(
            asset_names.contains(&"Precision torque driver".to_string()),
            "a known seeded phrase must be present as a tool-type asset name"
        );

        // ── Bubble invariant: every step tool resolves to an instance in the
        //    step's own center (the seed assigns one per mentioning center) ──
        let resp = test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/work-instruction-steps")
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        for step in body["data"].as_array().expect("steps array") {
            let center = step["work_center_id"].as_i64();
            if let Some(tools_text) = step["required_tools"].as_str() {
                for phrase in tools_text.split(',') {
                    let phrase = phrase.trim();
                    if phrase.is_empty() {
                        continue;
                    }
                    assert!(
                        rows.iter().any(|t| t["asset_name"].as_str() == Some(phrase)
                            && t["work_center_id"].as_i64() == center),
                        "step tool \"{phrase}\" must have an instance in the step's center"
                    );
                }
            }
        }
    }

    /// The instance round: the d037 seed places one instance per mentioning
    /// center with a generated SN, and POST find-or-creates the tool-type
    /// asset — the same name twice is two instances, not a duplicate error.
    #[rstest]
    #[tokio::test]
    async fn test_tools_create_and_placement(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::tools::config),
        )
        .await;

        // ── Placement invariant: the d037 seed leaves nothing unassigned,
        //    and every SN is generated and unique ────────────────────────────
        let centers = crucible_backend::services::work_centers_service::get_all_work_centers(db)
            .await
            .expect("centers load");
        let id_by_code: std::collections::HashMap<&str, i32> =
            centers.iter().map(|c| (c.code.as_str(), c.id)).collect();
        // A tool in no center must be binned, so every unassigned create case
        // below needs a real cage lot to name.
        let staging_lot = crucible_backend::services::inventory_lot_service::get_all_inventory_lots(db)
            .await
            .expect("cage lots load")
            .into_iter()
            .find(|l| l.lot_number == "LOT-EQP-01")
            .expect("d022 seeds the equipment staging bin")
            .id;

        let resp =
            test::call_service(&app, test::TestRequest::get().uri("/api/tools").to_request()).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let rows = body["data"].as_array().expect("tools array").clone();
        let mut sns: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for t in &rows {
            let name = t["asset_name"].as_str().expect("asset name");
            assert!(
                t["work_center_id"].as_i64().is_some(),
                "seeded instance of \"{name}\" must derive a placement from the steps' text"
            );
            assert!(
                t["work_station_id"].as_i64().is_some(),
                "seeded instance of \"{name}\" must be shelved in a cabinet"
            );
            let sn = t["serial_number"]
                .as_str()
                .unwrap_or_else(|| panic!("instance of \"{name}\" must have an SN"));
            assert!(
                sn.starts_with("SN-"),
                "SN \"{sn}\" must use the generated scheme"
            );
            assert!(
                sns.insert(sn),
                "SN \"{sn}\" must be unique across the registry"
            );
        }
        let instance_at = |name: &str, code: &str| -> bool {
            rows.iter().any(|t| {
                t["asset_name"].as_str() == Some(name)
                    && t["work_center_id"].as_i64()
                        == Some(*id_by_code.get(code).expect("seeded center") as i64)
            })
        };
        assert!(
            instance_at("Leak check rig", "WC-TEST"),
            "Leak check rig must be seeded in WC-TEST"
        );
        assert!(
            instance_at("CNC mill", "WC-MACH"),
            "CNC mill must be seeded in WC-MACH"
        );

        // ── POST valid: 201, generated SN, no location means Unassigned ─────
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/tools")
                .set_json(&serde_json::json!({
                    "name": "Api-test torque wrench",
                    "description": "created by the api test",
                    "inventory_lot_id": staging_lot,
                }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 201, "valid create must be 201");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["status"], "success");
        assert_eq!(body["data"]["asset_name"], "Api-test torque wrench");
        assert!(
            body["data"]["serial_number"]
                .as_str()
                .map_or(false, |sn| sn.starts_with("SN-")),
            "the SN is server-generated"
        );
        assert!(
            body["data"]["asset_id"].as_i64().is_some(),
            "the type must be an asset"
        );
        assert!(
            body["data"]["work_center_id"].is_null(),
            "an absent location is Unassigned"
        );
        assert_eq!(
            body["data"]["lot_number"], "LOT-EQP-01",
            "an unassigned tool reports the bin it stands in"
        );
        let first_sn = body["data"]["serial_number"].as_str().expect("sn").to_string();

        // ── POST the same name again: a second instance, not a duplicate ────
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/tools")
                .set_json(&serde_json::json!({ "name": "Api-test torque wrench", "inventory_lot_id": staging_lot }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 201, "the same type twice is two instances");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let second_sn = body["data"]["serial_number"].as_str().expect("sn");
        assert_ne!(second_sn, first_sn, "each instance gets its own SN");

        // ── POST blank name and unknown center: 422 ─────────────────────────
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/tools")
                .set_json(&serde_json::json!({ "name": "   " }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 422, "blank name must be rejected");

        // ── A tool in no center *and* no bin is a lost item: 422 ────────────
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/tools")
                .set_json(&serde_json::json!({ "name": "Api-test lost tool" }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 422, "an unassigned tool must name a cage lot");

        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/tools")
                .set_json(&serde_json::json!({ "name": "Api-test phantom bin", "inventory_lot_id": 999999 }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 422, "an unknown cage lot must be rejected");

        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/tools")
                .set_json(&serde_json::json!({
                    "name": "Api-test orphan tool",
                    "work_center_id": 999999,
                }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 422, "unknown center must be rejected");

        // ── POST with a real center places the instance ─────────────────────
        let assy = *id_by_code.get("WC-ASSY").expect("WC-ASSY seeded");
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/tools")
                .set_json(&serde_json::json!({
                    "name": "Api-test micrometer",
                    "work_center_id": assy,
                }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["work_center_id"].as_i64(), Some(assy as i64));
        // No cabinet named → shelved in the center's first, so a created tool is
        // never invisible in every cabinet panel.
        let stations_of = |code: &str| {
            let id = *id_by_code.get(code).expect("seeded center");
            crucible_backend::services::work_stations_service::get_work_stations_by_center(db, id)
        };
        let assy_stations = stations_of("WC-ASSY").await.expect("WC-ASSY stations");
        let cabinets: Vec<&i32> = assy_stations.iter().filter(|s| s.is_cabinet).map(|s| &s.id).collect();
        assert_eq!(cabinets.len(), 2, "d039 seeds two cabinets per center");
        assert_eq!(
            body["data"]["work_station_id"].as_i64(),
            Some(*cabinets[0] as i64),
            "create must default the shelf to the center's first cabinet by id"
        );

        // ── A cabinet that is missing, foreign, not a cabinet, or uncentered:
        //    every one of these would park the tool where no panel can show it ─
        let foreign = stations_of("WC-MACH")
            .await
            .expect("WC-MACH stations")
            .into_iter()
            .find(|s| s.is_cabinet)
            .expect("WC-MACH has a seeded cabinet");
        let bench = assy_stations
            .iter()
            .find(|s| !s.is_cabinet)
            .expect("WC-ASSY has a seeded station");
        for (label, payload) in [
            ("cabinet with no center", serde_json::json!({"name": "Api-test a", "work_station_id": cabinets[0]})),
            ("cabinet of another center", serde_json::json!({"name": "Api-test b", "work_center_id": assy, "work_station_id": foreign.id})),
            ("station that is not a cabinet", serde_json::json!({"name": "Api-test c", "work_center_id": assy, "work_station_id": bench.id})),
            ("unknown station", serde_json::json!({"name": "Api-test d", "work_center_id": assy, "work_station_id": 999999})),
        ] {
            let resp = test::call_service(
                &app,
                test::TestRequest::post().uri("/api/tools").set_json(&payload).to_request(),
            )
            .await;
            assert_eq!(resp.status(), 422, "{label} must be rejected");
        }

        // ── POST naming one of the center's cabinets shelves it there ───────
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/tools")
                .set_json(&serde_json::json!({
                    "name": "Api-test dial indicator",
                    "work_center_id": assy,
                    "work_station_id": cabinets[1],
                }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 201, "naming a real cabinet must be accepted");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["work_station_id"].as_i64(), Some(*cabinets[1] as i64));
    }
}