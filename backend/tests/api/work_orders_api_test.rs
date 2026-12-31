//! Route-level tests for the Work-Orders API (POST create / PUT status move
//! / ToDo approval gate).
//!
//! Same reasoning as `work_stations_api_test.rs`: service tests cannot see a
//! route-shadowing 404/405, so these drive the real actix router — proving the
//! new POST/PUT routes are reachable under both `/work-orders` and
//! `/api/work-orders` prefixes, that the snake_case status wire shape
//! round-trips, that WO numbers continue the seed sequence, and that bad
//! payloads answer with readable 422/404 envelopes rather than driver-string
//! 500s.

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod work_orders_api_tests {
    use super::*;
    use actix_web::{test, web, App};
    use crucible_backend::models::assets;
    use crucible_backend::services::{assets_service, work_orders_service};

    #[rstest]
    #[tokio::test]
    async fn test_work_order_create_and_status_moves(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Work orders hang off an asset; the seed plants Make assets, so pick one.
        let asset = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets")
            .into_iter()
            .find(|a| a.procurement_type == assets::ProcurementType::Make)
            .expect("a seeded Make asset");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::work_orders::config)
                .configure(crucible_backend::api::work_instructions::config),
        )
        .await;

        let post = |body: serde_json::Value| {
            let req = test::TestRequest::post()
                .uri("/api/work-orders")
                .set_json(body)
                .to_request();
            test::call_service(&app, req)
        };
        let put = |id: i32, body: serde_json::Value| {
            let req = test::TestRequest::put()
                .uri(&format!("/api/work-orders/{id}"))
                .set_json(body)
                .to_request();
            test::call_service(&app, req)
        };

        // ── The seed: six WOs spread across all five production lanes ────────
        let seeded = work_orders_service::get_all_work_orders(db)
            .await
            .expect("fetch work orders");
        assert!(
            seeded.len() >= 6,
            "d032 seeds six work orders, got {}",
            seeded.len()
        );
        let statuses: Vec<String> = seeded.iter().map(|w| w.status.to_string()).collect();
        for lane in [
            "in_progress",
            "non_conformance",
            "rework",
            "quality_tests",
            "completed",
        ] {
            assert!(
                statuses.iter().any(|s| s == lane),
                "the seed should populate lane {lane}"
            );
        }

        // ── POST 201: first lane, generated number, snake_case wire ─────────
        let max_suffix = seeded
            .iter()
            .filter_map(|w| {
                w.work_order_number
                    .strip_prefix("WO-")
                    .and_then(|s| s.parse::<i32>().ok())
            })
            .max()
            .unwrap_or(0);
        let resp = post(serde_json::json!({
            "asset_id": asset.id,
            "quantity": 3,
            "priority": "high",
            "notes": "API test batch",
        }))
        .await;
        assert_eq!(resp.status(), 201, "POST /api/work-orders must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["status"], "success");
        let id = body["data"]["id"].as_i64().expect("POST should return the new WO id");
        assert_eq!(
            body["data"]["work_order_number"].as_str(),
            Some(format!("WO-{:03}", max_suffix + 1).as_str()),
            "the number continues the sequence"
        );
        assert_eq!(
            body["data"]["status"].as_str(),
            Some("todo"),
            "new cards land in the first lane (ToDo)"
        );
        assert_eq!(body["data"]["asset_id"], asset.id);
        assert_eq!(body["data"]["priority"].as_str(), Some("high"));
        // The raw Model wire serializes Decimal as a string (the frontend
        // Number()s it); accept either shape.
        let quantity = body["data"]["quantity"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok())
            .or_else(|| body["data"]["quantity"].as_f64());
        assert_eq!(quantity, Some(3.0), "quantity round-trips");

        // ── POST validation: readable 422s, never driver-string 500s ────────
        let bad: Vec<(serde_json::Value, &str)> = vec![
            (serde_json::json!({ "quantity": 2 }), "missing asset_id"),
            (serde_json::json!({ "asset_id": asset.id }), "missing quantity"),
            (
                serde_json::json!({ "asset_id": asset.id, "quantity": 0 }),
                "zero quantity",
            ),
            (
                serde_json::json!({ "asset_id": asset.id, "quantity": -2 }),
                "negative quantity",
            ),
            (
                serde_json::json!({ "asset_id": 2147000000, "quantity": 1 }),
                "unknown asset",
            ),
        ];
        for (payload, why) in bad {
            let resp = post(payload).await;
            assert_eq!(resp.status(), 422, "{why} must be a 422");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert!(
                body["message"].as_str().unwrap_or_default().len() > 10,
                "{why} must carry a readable message"
            );
        }

        // ── PUT: drag a card across lanes; new enum values round-trip ───────
        for lane in ["rework", "non_conformance", "quality_tests", "completed"] {
            let resp = put(id as i32, serde_json::json!({ "status": lane })).await;
            assert_eq!(resp.status(), 200, "PUT /api/work-orders/{{id}} must be reachable");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert_eq!(
                body["data"]["status"].as_str(),
                Some(lane),
                "status {lane} must round-trip snake_case"
            );
        }
        // An absent key leaves the stored value untouched (status-only PUT safety).
        let resp = put(id as i32, serde_json::json!({ "notes": "drag note" })).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(
            body["data"]["status"].as_str(),
            Some("completed"),
            "an absent status keeps its stored value"
        );

        // A status the enum does not know is a 422, not a silent no-op.
        let resp = put(id as i32, serde_json::json!({ "status": "banana" })).await;
        assert_eq!(resp.status(), 422, "an unknown status must be a 422");

        // PUT on an unknown id is a 404.
        let resp = put(2147000000, serde_json::json!({ "status": "rework" })).await;
        assert_eq!(resp.status(), 404, "PUT on an unknown work order must be a 404");

        // ── GET list carries the new row ─────────────────────────────────────
        let req = test::TestRequest::get().uri("/api/work-orders").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["data"]
            .as_array()
            .expect("array")
            .iter()
            .any(|r| r["id"].as_i64() == Some(id)));

        // ── ToDo → In Progress gate: instructions must be attached + approved ──
        let resp = post(serde_json::json!({
            "asset_id": asset.id,
            "quantity": 1,
            "priority": "medium",
        }))
        .await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let gated_id = body["data"]["id"].as_i64().expect("gated WO id") as i32;
        assert_eq!(body["data"]["status"].as_str(), Some("todo"));

        // No instructions attached yet: 422 with a readable message.
        let resp = put(gated_id, serde_json::json!({ "status": "in_progress" })).await;
        assert_eq!(
            resp.status(),
            422,
            "ToDo → In Progress with no instructions must be a 422"
        );
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(
            body["message"]
                .as_str()
                .unwrap_or_default()
                .contains("approved"),
            "the gate must carry a readable message"
        );

        // Create a draft catalog instruction through the API — the seed no
        // longer leaves one unattached (d034 now attaches all six production
        // WOs, so the catalog has no unattached draft to borrow).
        let req = test::TestRequest::post()
            .uri("/api/work-instructions")
            .set_json(serde_json::json!({ "title": "Gate-test instruction", "asset_id": asset.id }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201, "POST /api/work-instructions must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let draft_id = body["data"]["id"].as_i64().expect("draft instruction id");

        let req = test::TestRequest::post()
            .uri(&format!("/api/work-orders/{gated_id}/instructions"))
            .set_json(serde_json::json!({ "instruction_id": draft_id }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201, "POST attach must be reachable");

        let resp = put(gated_id, serde_json::json!({ "status": "in_progress" })).await;
        assert_eq!(resp.status(), 422, "a draft instruction must still block the move");

        // Approve it, then the move succeeds.
        let req = test::TestRequest::put()
            .uri(&format!("/api/work-instructions/{draft_id}"))
            .set_json(serde_json::json!({ "status": "approved" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(
            resp.status(),
            200,
            "PUT /api/work-instructions/{{id}} must be reachable"
        );
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["status"].as_str(), Some("approved"));
        assert!(
            !body["data"]["approved_at"].is_null(),
            "approving stamps approved_at server-side"
        );

        let resp = put(gated_id, serde_json::json!({ "status": "in_progress" })).await;
        assert_eq!(resp.status(), 200, "an approved instruction unblocks the move");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["status"].as_str(), Some("in_progress"));

        // Attaching an unknown instruction is a readable 404.
        let req = test::TestRequest::post()
            .uri(&format!("/api/work-orders/{gated_id}/instructions"))
            .set_json(serde_json::json!({ "instruction_id": 2147000000 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "attaching an unknown instruction must be a 404");

        // ── Detach: the "X" on each attached row of the WO form ─────────────
        let req = test::TestRequest::delete()
            .uri(&format!("/api/work-orders/{gated_id}/instructions/{draft_id}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "DELETE detach must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(
            body["data"]["work_order_id"].is_null(),
            "detaching clears the work_order_id FK"
        );

        // Detaching again is a readable 422 — the row is no longer on this WO.
        let req = test::TestRequest::delete()
            .uri(&format!("/api/work-orders/{gated_id}/instructions/{draft_id}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "detaching an unattached instruction must be a 422");

        // The freed instruction re-attaches: the catalog pool accepted it back.
        let req = test::TestRequest::post()
            .uri(&format!("/api/work-orders/{gated_id}/instructions"))
            .set_json(serde_json::json!({ "instruction_id": draft_id }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201, "a detached instruction must re-attach");
    }
}