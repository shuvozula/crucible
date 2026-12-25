//! Route-level tests for the equipment registry (Settings → Equipment, spec
//! 2026-12-24).
//!
//! The invariant that matters: a row is one physical machine of a machine
//! *type*, so one asset may have as many instances as the shop owns and placing
//! one moves no stock — the registry records what the shop owns and where it
//! stands, not what is on the shelf. Service tests cannot see a route-shadowing
//! 405, so these drive the real actix router. One fat test per DB boot, house
//! style.

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod equipment_api_tests {
    use super::*;
    use actix_web::{test, web, App};
    use crucible_backend::services::{assets_service, equipment_service, inventory_service, work_centers_service};

    #[rstest]
    #[tokio::test]
    async fn test_equipment_registry(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::equipment::config)
                .configure(crucible_backend::api::work_stations::config),
        )
        .await;

        // An unplaced machine must be binned, so every unplaced create below
        // names the staging cage lot d022 seeds for exactly that.
        let staging_lot = crucible_backend::services::inventory_lot_service::get_all_inventory_lots(db)
            .await
            .expect("cage lots load")
            .into_iter()
            .find(|l| l.lot_number == "LOT-EQP-01")
            .expect("d022 seeds the equipment staging bin")
            .id;

        // ── Both prefixes serve the registry with its type joined in ────────
        let mut rows: Vec<serde_json::Value> = Vec::new();
        for uri in ["/equipment", "/api/equipment"] {
            let resp = test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
            assert_eq!(resp.status(), 200, "{uri} must be reachable");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert_eq!(body["status"], "success");
            rows = body["data"].as_array().expect("data array").clone();
        }
        assert!(!rows.is_empty(), "d041 populates the registry");
        assert!(
            rows.iter().all(|r| !r["asset_code"].as_str().unwrap_or_default().is_empty()
                && !r["asset_name"].as_str().unwrap_or_default().is_empty()
                && r["serial_number"].as_str().unwrap_or_default().starts_with("EQ-")),
            "every instance carries its joined machine type and a generated serial"
        );

        // ── GET by id -> 200, unknown -> 404 ───────────────────────────────
        let resp = test::call_service(
            &app,
            test::TestRequest::get().uri(&format!("/api/equipment/{}", rows[0]["id"])).to_request(),
        )
        .await;
        assert_eq!(resp.status(), 200, "GET /api/equipment/{{id}} must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["id"], rows[0]["id"]);

        let resp = test::call_service(&app, test::TestRequest::get().uri("/api/equipment/999999").to_request()).await;
        assert_eq!(resp.status(), 404, "an unknown equipment id must be a 404");

        // ── Un-place a seeded instance ──────────────────────────────────────
        // An explicit null is the only way to clear the link, per decision 9.
        let asset = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets")
            .into_iter()
            .find(|a| a.is_equipment)
            .expect("a seeded equipment asset");
        let installed = equipment_service::get_all_equipment(db)
            .await
            .expect("fetch equipment")
            .into_iter()
            .find(|e| e.equipment.asset_id == asset.id && e.equipment.work_station_id.is_some())
            .expect("the seed installs every equipment unit");
        let resp = test::call_service(
            &app,
            test::TestRequest::put()
                .uri(&format!("/api/equipment/{}", installed.equipment.id))
                .set_json(serde_json::json!({ "work_station_id": null }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 200, "an explicit null clears the placement");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["data"]["work_station_id"].is_null());
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("stock row");
        assert_eq!(stock.quantity, 1, "un-placing moves no stock; d029's qty-1 stands");

        // ── POST 201; the serial is generated server-side ──────────────────
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/equipment")
                .set_json(serde_json::json!({ "asset_id": asset.id, "serial_number": "EQ-HIJACK", "description": "Hand-built instance", "inventory_lot_id": staging_lot }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 201, "POST /api/equipment must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let new_id = body["data"]["id"].as_i64().expect("POST returns the new instance");
        assert_ne!(body["data"]["serial_number"], "EQ-HIJACK", "the client never sets the serial");
        assert!(body["data"]["serial_number"].as_str().unwrap_or_default().starts_with("EQ-"));
        assert_eq!(body["data"]["asset_name"], asset.name);
        assert!(body["data"]["work_station_id"].is_null(), "a fresh instance starts unplaced");
        assert_eq!(
            body["data"]["lot_number"], "LOT-EQP-01",
            "an unplaced machine reports the bin it stands in"
        );

        // ── POST validation, each a 422 and not a 500 ──────────────────────
        let cases: Vec<(serde_json::Value, &str)> = vec![
            (serde_json::json!({ "description": "No Asset" }), "asset_id is required"),
            (serde_json::json!({ "asset_id": 999999 }), "an unknown asset"),
            (serde_json::json!({ "asset_id": asset.id, "work_station_id": 999999 }), "an unknown station"),
            (serde_json::json!({ "asset_id": asset.id, "work_station_id": "east" }), "a non-integer station"),
            (
                serde_json::json!({ "asset_id": asset.id }),
                "a machine in no work center and no cage lot is a lost item",
            ),
            (
                serde_json::json!({ "asset_id": asset.id, "inventory_lot_id": 999999 }),
                "an unknown cage lot",
            ),
        ];
        for (payload, why) in cases {
            let resp = test::call_service(
                &app,
                test::TestRequest::post().uri("/api/equipment").set_json(payload).to_request(),
            )
            .await;
            assert_eq!(resp.status(), 422, "{why} must be a 422");
        }

        // ── PUT merge, and placing is not a stock movement ─────────────────
        let center_id = work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch work centers")
            .first()
            .expect("a seeded work center")
            .id;
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/work-stations")
                .set_json(serde_json::json!({
                    "workCenterId": center_id, "code": "WS-EQP-01",
                    "name": "Equipment Test Station", "kind": "bench",
                }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 201, "the test station auto-places");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let station_id = body["data"]["id"].as_i64().expect("station id");

        let put = |payload: serde_json::Value| {
            let req = test::TestRequest::put()
                .uri(&format!("/api/equipment/{new_id}"))
                .set_json(payload)
                .to_request();
            test::call_service(&app, req)
        };

        // Standing a machine at a station records where it is, nothing more.
        let resp = put(serde_json::json!({ "work_station_id": station_id, "pos_x": 12.5 })).await;
        assert_eq!(resp.status(), 200, "placing an instance must work");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["work_station_id"], station_id);
        assert_eq!(body["data"]["pos_x"], 12.5);
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("stock row");
        assert_eq!(stock.quantity, 1, "placing a machine is not a stock movement");

        // An absent key keeps its stored value — merge, not replace.
        let resp = put(serde_json::json!({ "description": "Renamed instance" })).await;
        assert_eq!(resp.status(), 200, "PUT /api/equipment/{{id}} must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["description"], "Renamed instance");
        assert_eq!(body["data"]["work_station_id"], station_id, "an absent work_station_id keeps its stored value");

        // Un-placing into nothing is a lost item: the *merged* row must keep a
        // center, a station, or a bin, so clearing both without binning 422s.
        let resp = put(serde_json::json!({ "work_station_id": null, "inventory_lot_id": null })).await;
        assert_eq!(resp.status(), 422, "un-placing a machine binned nowhere must be rejected");

        // A second instance of the same asset installs as readily as the first —
        // the cap decision 5 implied is gone, and so is the 422 that enforced it.
        // It waits in the staging cage until it is installed.
        let resp = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/equipment")
                .set_json(serde_json::json!({ "asset_id": asset.id, "inventory_lot_id": staging_lot }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 201, "one asset may have as many instances as the shop owns");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let spare_id = body["data"]["id"].as_i64().expect("second instance id");
        let resp = test::call_service(
            &app,
            test::TestRequest::put()
                .uri(&format!("/api/equipment/{spare_id}"))
                .set_json(serde_json::json!({ "work_station_id": station_id }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 200, "the second instance installs at the same station");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["work_station_id"], station_id);
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("stock row");
        assert_eq!(stock.quantity, 1, "two machines of one type spend one aggregate unit");

        let resp = test::call_service(
            &app,
            test::TestRequest::put()
                .uri("/api/equipment/999999")
                .set_json(serde_json::json!({ "description": "Ghost" }))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 404, "PUT on an unknown id must be a 404");

        // ── DELETE -> 200, then 404 ────────────────────────────────────────
        let resp = test::call_service(&app, test::TestRequest::delete().uri(&format!("/api/equipment/{spare_id}")).to_request()).await;
        assert_eq!(resp.status(), 200, "DELETE /api/equipment/{{id}} must be reachable");

        let resp = test::call_service(&app, test::TestRequest::delete().uri(&format!("/api/equipment/{spare_id}")).to_request()).await;
        assert_eq!(resp.status(), 404, "deleting twice must be a 404");
    }
}