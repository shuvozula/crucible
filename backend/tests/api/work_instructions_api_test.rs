//! Route-level tests for the Work-Instructions catalog API (POST create).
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
    use crucible_backend::services::assets_service;

    #[rstest]
    #[tokio::test]
    async fn test_work_instruction_create(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // The optional asset link points at a real asset; the seed plants them.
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
}