//! Route-level tests for the Work-Instructions catalog API (POST create) and
//! the cross-center step-routing view (spec 2026-12-20).
//!
//! Same reasoning as `work_orders_api_test.rs`: service tests cannot see a
//! route-shadowing 404/405, so these drive the real actix router — proving
//! the new POST route is reachable under both `/work-instructions` and
//! `/api/work-instructions` prefixes, that catalog entries always force to
//! `draft` with a default version and no work-order attachment, and that bad
//! payloads answer with readable 422 envelopes rather than driver-string 500s.

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod work_instructions_api_tests {
    use super::*;
    use actix_web::{test, web, App};
    use crucible_backend::services::{assets_service, tools_service, work_centers_service};
    use std::collections::{HashMap, HashSet};

    #[rstest]
    #[tokio::test]
    async fn test_work_instruction_create(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // The asset link is compulsory (spec 2026-12-26); the seed plants assets.
        let asset = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets")
            .into_iter()
            .next()
            .expect("a seeded asset");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::work_instructions::config),
        )
        .await;

        let post = |uri: &str, body: serde_json::Value| {
            let req = test::TestRequest::post()
                .uri(uri)
                .set_json(body)
                .to_request();
            test::call_service(&app, req)
        };

        // ── POST 201 (unprefixed): forced draft, default version, unattached ─
        let resp = post(
            "/work-instructions",
            serde_json::json!({
                "title": "  Torque the clamp bolts  ",
                "status": "approved",
                "asset_id": asset.id,
            }),
        )
        .await;
        assert_eq!(resp.status(), 201, "POST /work-instructions must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["status"], "success");
        let id = body["data"]["id"].as_i64().expect("POST should return the new instruction id");
        assert_eq!(
            body["data"]["title"].as_str(),
            Some("Torque the clamp bolts"),
            "the title is stored trimmed"
        );
        assert_eq!(
            body["data"]["status"].as_str(),
            Some("draft"),
            "catalog entries always start as draft, even when the body asks otherwise"
        );
        assert_eq!(body["data"]["version"].as_str(), Some("1.0"), "version defaults to 1.0");
        assert!(
            body["data"]["work_order_id"].is_null(),
            "standalone entries stay unattached"
        );

        // ── POST 201 (prefixed): optional fields + explicit version round-trip ─
        let resp = post(
            "/api/work-instructions",
            serde_json::json!({
                "title": "Inspection routine",
                "version": "2.1",
                "description": "Visual check before release",
                "content": "1. Inspect welds\n2. Log the batch",
                "asset_id": asset.id,
            }),
        )
        .await;
        assert_eq!(resp.status(), 201, "POST /api/work-instructions must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let linked_id = body["data"]["id"].as_i64().expect("second instruction id");
        assert_eq!(body["data"]["version"].as_str(), Some("2.1"));
        assert_eq!(body["data"]["asset_id"], asset.id);
        assert_eq!(body["data"]["status"].as_str(), Some("draft"));

        // ── POST validation: readable 422s, never driver-string 500s ────────
        let bad: Vec<(serde_json::Value, &str)> = vec![
            (serde_json::json!({}), "missing title"),
            (serde_json::json!({ "title": "   " }), "blank title"),
            (serde_json::json!({ "title": "x" }), "missing asset"),
            (
                serde_json::json!({ "title": "x", "asset_id": 2147000000 }),
                "unknown asset",
            ),
        ];
        for (payload, why) in bad {
            let resp = post("/api/work-instructions", payload).await;
            assert_eq!(resp.status(), 422, "{why} must be a 422");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert!(
                body["message"].as_str().unwrap_or_default().len() > 10,
                "{why} must carry a readable message"
            );
        }

        // ── GET list carries both new rows ──────────────────────────────────
        let req = test::TestRequest::get().uri("/api/work-instructions").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let listed: Vec<i64> = body["data"]
            .as_array()
            .expect("array")
            .iter()
            .filter_map(|r| r["id"].as_i64())
            .collect();
        assert!(listed.contains(&id), "the new instruction appears in the catalog");
        assert!(listed.contains(&linked_id), "the asset-linked instruction appears too");
    }

    /// The routing view — one fat test: every assertion below needs the same
    /// migrated DB, and each one pays a full container boot.
    #[rstest]
    #[tokio::test]
    async fn test_work_instruction_step_routing(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::work_instructions::config),
        )
        .await;

        // A macro, not a closure: a closure returning a future that borrows
        // both `app` and its argument outlives the borrow checker's patience.
        macro_rules! get_steps {
            ($uri:expr) => {
                test::call_service(&app, test::TestRequest::get().uri($uri).to_request()).await
            };
        }

        // ── Both prefixes serve the same view ──────────────────────────────
        let mut rows = Vec::new();
        for uri in ["/work-instruction-steps", "/api/work-instruction-steps"] {
            let resp = get_steps!(uri);
            assert_eq!(resp.status(), 200, "{uri} must be reachable");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert_eq!(body["status"], "success");
            rows = body["data"].as_array().expect("array").clone();
        }
        assert!(!rows.is_empty(), "the seed plants instruction steps");

        // ── The seed tags steps with a center (m035 columns + edited d034) ──
        let sample = rows
            .iter()
            .find(|r| !r["work_center_id"].is_null())
            .expect("seeded steps carry a work center");
        assert!(
            sample["work_center_name"].as_str().is_some(),
            "rows are enriched with the center name"
        );
        assert!(
            sample["instruction_title"].as_str().is_some(),
            "rows are enriched with the instruction title"
        );

        // ── The seed exercises nesting and a cross-center instruction ──────
        assert!(
            rows.iter().any(|r| r["parent_step_id"].as_i64().is_some()),
            "the seed plants child steps"
        );
        let mut centers_per_instruction: HashMap<i64, HashSet<i64>> = HashMap::new();
        for r in &rows {
            if let (Some(i), Some(c)) = (r["work_instruction_id"].as_i64(), r["work_center_id"].as_i64()) {
                centers_per_instruction.entry(i).or_default().insert(c);
            }
        }
        assert!(
            centers_per_instruction.values().any(|c| c.len() > 1),
            "at least one instruction routes across centers"
        );

        // ── Station pins (m035 column + d034 pins): every step pins a bench ─
        // 2026-12-22: all seed data routes through work stations, so no
        // center-assigned step stays unpinned any more.
        let pinned: Vec<&serde_json::Value> = rows
            .iter()
            .filter(|r| r["work_station_id"].as_i64().is_some())
        .collect();
        assert_eq!(
            pinned.len(),
            rows.len(),
            "d034 pins every seeded step to a bench"
        );
        for r in &pinned {
            assert!(
                r["work_station_name"].as_str().is_some(),
                "pinned rows are enriched with the station name"
            );
        }

        // ── Run order, children included: (step_number, sub_number) ─────────
        let instruction_id = sample["work_instruction_id"].as_i64().expect("instruction id");
        let key = |r: &serde_json::Value| {
            (
                r["step_number"].as_i64().unwrap_or(0),
                r["sub_number"].as_i64().unwrap_or(0),
            )
        };
        let of_one: Vec<&serde_json::Value> = rows
            .iter()
            .filter(|r| r["work_instruction_id"].as_i64() == Some(instruction_id))
            .collect();
        assert!(of_one.len() > 1, "the sample instruction has several steps");
        for pair in of_one.windows(2) {
            assert!(
                key(pair[0]) <= key(pair[1]),
                "steps arrive in run order, children right after their parent"
            );
        }

        // ── The center filter narrows to that center's steps ────────────────
        let center_id = sample["work_center_id"].as_i64().expect("center id");
        let resp = get_steps!(&format!("/api/work-instruction-steps?work_center_id={center_id}"));
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let filtered = body["data"].as_array().expect("array");
        assert!(!filtered.is_empty(), "the filter matches its own center");
        assert!(
            filtered
                .iter()
                .all(|r| r["work_center_id"].as_i64() == Some(center_id)),
            "every returned row belongs to the filtered center"
        );

        // ── The work-order filter resolves through the instruction link ─────
        if let Some(wo) = rows.iter().find(|r| !r["work_order_id"].is_null()) {
            let wo_id = wo["work_order_id"].as_i64().expect("work order id");
            let resp = get_steps!(&format!("/api/work-instruction-steps?work_order_id={wo_id}"));
            assert_eq!(resp.status(), 200);
            let body: serde_json::Value = test::read_body_json(resp).await;
            let scoped = body["data"].as_array().expect("array");
            assert!(!scoped.is_empty(), "the order's steps are returned");
            assert!(
                scoped
                    .iter()
                    .all(|r| r["work_order_id"].as_i64() == Some(wo_id)),
                "no step from another work order leaks in"
            );
            assert!(
                scoped.iter().all(|r| r["work_order_number"].as_str().is_some()),
                "rows are enriched with the work-order number"
            );
        }

        // ── A non-integer filter is a readable 422, not a driver 500 ────────
        let resp = get_steps!("/api/work-instruction-steps?work_center_id=abc");
        assert_eq!(resp.status(), 422);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(
            body["message"].as_str().unwrap_or_default().len() > 10,
            "the bad filter must carry a readable message"
        );
    }

    /// Step authoring (spec 2026-12-26): POST /work-instructions/{id}/steps —
    /// both prefixes, the auto-numbering and nesting contract, the three-level
    /// depth cap, and the readable 422/404s. One fat test: every assertion
    /// needs the same migrated DB, and each one pays a full container boot.
    #[rstest]
    #[tokio::test]
    async fn test_work_instruction_step_authoring(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::work_instructions::config),
        )
        .await;

        let asset = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets")
            .into_iter()
            .next()
            .expect("a seeded asset");
        let center = work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch centers")
            .into_iter()
            .next()
            .expect("a seeded center");
        let tool_id = tools_service::get_all_tools(db)
            .await
            .expect("fetch tools")
            .into_iter()
            .next()
            .expect("a seeded tool")
            .tool
            .id;

        let post_step = |instruction_id: i64, uri: &str, body: serde_json::Value| {
            let req = test::TestRequest::post()
                .uri(&format!("/api/work-instructions/{instruction_id}{uri}"))
                .set_json(body)
                .to_request();
            test::call_service(&app, req)
        };

        // A fresh instruction to author onto (the asset link is compulsory).
        let req = test::TestRequest::post()
            .uri("/api/work-instructions")
            .set_json(serde_json::json!({ "title": "Authoring target", "asset_id": asset.id }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let wi_id = body["data"]["id"].as_i64().expect("instruction id");

        // ── First step: 201, auto-numbered 1/0, authored fields round-trip ──
        let first = serde_json::json!({
            "description": "Deburr the weld seam",
            "work_center_id": center.id,
            "deliver_to_location": "QC bench",
            "estimated_time": 12.5,
            "tool_ids": [tool_id],
        });
        let resp = post_step(wi_id, "/steps", first.clone()).await;
        assert_eq!(resp.status(), 201, "POST .../steps must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let step1_id = body["data"]["id"].as_i64().expect("step id");
        assert_eq!(body["data"]["step_number"].as_i64(), Some(1));
        assert_eq!(body["data"]["sub_number"].as_i64(), Some(0));
        assert_eq!(body["data"]["deliver_to_location"].as_str(), Some("QC bench"));

        // The bare prefix serves the same route; numbers auto-increment.
        let req = test::TestRequest::post()
            .uri(&format!("/work-instructions/{wi_id}/steps"))
            .set_json(first)
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201, "the bare prefix must serve POST too");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["data"]["id"].as_i64().is_some(), "the second step gets an id");
        assert_eq!(body["data"]["step_number"].as_i64(), Some(2));

        // ── Nesting: a child shares its parent's step number ────────────────
        let resp = post_step(wi_id, "/steps", serde_json::json!({
            "description": "Gauge the deburr",
            "work_center_id": center.id,
            "deliver_to_location": "Final assembly",
            "parent_step_id": step1_id,
        })).await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let child_id = body["data"]["id"].as_i64().expect("child step id");
        assert_eq!(body["data"]["step_number"].as_i64(), Some(1), "a child shares its parent's step number");
        assert_eq!(body["data"]["sub_number"].as_i64(), Some(1));

        let resp = post_step(wi_id, "/steps", serde_json::json!({
            "description": "Log the gauge reading",
            "work_center_id": center.id,
            "deliver_to_location": "Complete",
            "parent_step_id": child_id,
        })).await;
        assert_eq!(resp.status(), 201, "three levels are allowed");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let grandchild_id = body["data"]["id"].as_i64().expect("grandchild step id");
        assert_eq!(body["data"]["step_number"].as_i64(), Some(1));
        assert_eq!(body["data"]["sub_number"].as_i64(), Some(1));

        // ── The depth cap: a fourth level is a readable 422 ─────────────────
        let resp = post_step(wi_id, "/steps", serde_json::json!({
            "description": "One level too many",
            "work_center_id": center.id,
            "deliver_to_location": "Complete",
            "parent_step_id": grandchild_id,
        })).await;
        assert_eq!(resp.status(), 422, "steps nest at most three levels");

        // ── A step from another instruction is not a valid parent ───────────
        let resp = test::call_service(&app, test::TestRequest::get().uri("/api/work-instruction-steps").to_request()).await;
        let body: serde_json::Value = test::read_body_json(resp).await;
        let foreign_parent = body["data"]
            .as_array()
            .expect("array")
            .first()
            .expect("seeded steps")["id"]
            .as_i64()
            .expect("seeded step id");
        let resp = post_step(wi_id, "/steps", serde_json::json!({
            "description": "Wrong parent",
            "work_center_id": center.id,
            "deliver_to_location": "Complete",
            "parent_step_id": foreign_parent,
        })).await;
        assert_eq!(resp.status(), 422, "a foreign parent must be a readable 422");

        // ── Readable 422s for the required fields and unknown tools ─────────
        let bad: Vec<(serde_json::Value, &str)> = vec![
            (
                serde_json::json!({ "work_center_id": center.id, "deliver_to_location": "x" }),
                "missing description",
            ),
            (
                serde_json::json!({ "description": "x", "work_center_id": center.id }),
                "missing deliver-to",
            ),
            (
                serde_json::json!({ "description": "x", "deliver_to_location": "x" }),
                "missing work center",
            ),
            (
                serde_json::json!({
                    "description": "x",
                    "work_center_id": center.id,
                    "deliver_to_location": "x",
                    "tool_ids": [2147000000],
                }),
                "unknown tool",
            ),
        ];
        for (payload, why) in bad {
            let resp = post_step(wi_id, "/steps", payload).await;
            assert_eq!(resp.status(), 422, "{why} must be a 422");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert!(
                body["message"].as_str().unwrap_or_default().len() > 10,
                "{why} must carry a readable message"
            );
        }

        // ── An unknown instruction is a 404, not a step-creation 500 ────────
        let resp = post_step(2147000000, "/steps", serde_json::json!({
            "description": "x",
            "work_center_id": center.id,
            "deliver_to_location": "x",
        })).await;
        assert_eq!(resp.status(), 404, "an unknown instruction must be a 404");

        // ── The routing view carries the authored fields ────────────────────
        let resp = test::call_service(&app, test::TestRequest::get().uri("/api/work-instruction-steps").to_request()).await;
        let body: serde_json::Value = test::read_body_json(resp).await;
        let ours: Vec<&serde_json::Value> = body["data"]
            .as_array()
            .expect("array")
            .iter()
            .filter(|r| r["work_instruction_id"].as_i64() == Some(wi_id))
            .collect();
        assert_eq!(ours.len(), 4, "both prefixes' steps plus the nested chain");
        let top = ours.iter().find(|r| r["id"].as_i64() == Some(step1_id)).expect("first step");
        assert_eq!(top["deliver_to_location"].as_str(), Some("QC bench"));
        assert_eq!(top["tool_ids"].as_array().expect("tool_ids").len(), 1);
        assert_eq!(top["tool_ids"][0].as_i64(), Some(tool_id as i64));
    }
}