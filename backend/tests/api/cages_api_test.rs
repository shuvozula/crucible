//! Route-level tests for the cage catalog API.
//!
//! Same reasoning as `inventory_items_api_test.rs`: service tests call the
//! service layer directly and cannot see a route-shadowing 405, so these drive
//! the real actix router and prove all five methods reachable, with every
//! validation path answering 422/404 readably rather than a 500 carrying a
//! driver error string.

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod cages_api_tests {
    use super::*;
    use actix_web::{test, web, App};

    /// Every method resolves; duplicate codes, blank fields and unknown ids
    /// answer readably instead of leaking a Postgres violation string.
    #[rstest]
    #[tokio::test]
    async fn test_cage_routes_resolve_and_validate(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::cages::config),
        )
        .await;

        let post = |body: serde_json::Value| {
            let req = test::TestRequest::post().uri("/api/cages").set_json(body).to_request();
            test::call_service(&app, req)
        };

        // ── POST 201 ──────────────────────────────────────────────────────
        let resp = post(serde_json::json!({ "code": "CAGE-API-01", "name": "Routed Cage" })).await;
        assert_eq!(resp.status(), 201, "POST /api/cages must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let id = body["data"]["id"].as_i64().expect("POST should return the new cage");
        assert_eq!(body["data"]["code"], "CAGE-API-01");

        // ── POST validation, each a 422 and not a 500 ─────────────────────
        let cases: Vec<(serde_json::Value, &str)> = vec![
            (serde_json::json!({ "name": "No Code" }), "code is required"),
            (serde_json::json!({ "code": "CAGE-API-02" }), "name is required"),
            (serde_json::json!({ "code": "   ", "name": "Blank Code" }), "a blank code is absent, not a cage"),
            (serde_json::json!({ "code": "CAGE-API-01", "name": "Duplicate" }), "duplicate code"),
        ];
        for (payload, why) in cases {
            let resp = post(payload).await;
            assert_eq!(resp.status(), 422, "{why} must be a 422");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert!(
                body["message"].as_str().unwrap_or_default().len() > 10,
                "{why} must carry a readable message, got {body}"
            );
        }

        // ── GET list -> 200 ───────────────────────────────────────────────
        let req = test::TestRequest::get().uri("/api/cages").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/cages must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(
            body["data"]
                .as_array()
                .expect("data should be an array")
                .iter()
                .any(|r| r["id"].as_i64() == Some(id)),
            "the new cage should be in the list"
        );

        // ── GET by id -> 200, unknown -> 404 ──────────────────────────────
        let req = test::TestRequest::get().uri(&format!("/api/cages/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/cages/{{id}} must be reachable");

        let req = test::TestRequest::get().uri("/api/cages/999999").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "an unknown cage id must be a 404");

        // ── PUT -> 200, merge semantics ───────────────────────────────────
        let req = test::TestRequest::put()
            .uri(&format!("/api/cages/{id}"))
            .set_json(serde_json::json!({ "name": "Renamed Cage" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "PUT /api/cages/{{id}} must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["name"], "Renamed Cage");
        assert_eq!(body["data"]["code"], "CAGE-API-01", "an absent code keeps its stored value");

        // A code another cage holds is a 422; keeping its own is not.
        let resp = post(serde_json::json!({ "code": "CAGE-API-02", "name": "Second Cage" })).await;
        assert_eq!(resp.status(), 201);
        let _: serde_json::Value = test::read_body_json(resp).await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/cages/{id}"))
            .set_json(serde_json::json!({ "code": "CAGE-API-02" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "a code another cage holds must be a 422");

        let req = test::TestRequest::put()
            .uri(&format!("/api/cages/{id}"))
            .set_json(serde_json::json!({ "code": "CAGE-API-01" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "a PUT keeping its own code must not trip the uniqueness check");

        let req = test::TestRequest::put()
            .uri("/api/cages/999999")
            .set_json(serde_json::json!({ "name": "Ghost" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "PUT on an unknown cage must be a 404");

        let req = test::TestRequest::put()
            .uri(&format!("/api/cages/{id}"))
            .set_json(serde_json::json!({}))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "an empty PUT body must not pass silently");

        // ── Floor-plan positions (m20261213_023) ─────────────────────────
        // The first cage was created without a position: NULL — the map's
        // auto-grid handles it.
        let req = test::TestRequest::get().uri(&format!("/api/cages/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["data"]["pos_x"].is_null(), "a cage created without a position is NULL");

        // A POST round-trips a position.
        let resp = post(serde_json::json!({ "code": "CAGE-API-03", "name": "Placed Cage", "pos_x": 320, "pos_y": 240 })).await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let placed = body["data"]["id"].as_i64().expect("POST should return the placed cage");
        assert_eq!(body["data"]["pos_x"], 320);
        assert_eq!(body["data"]["pos_y"], 240);

        // A position-only PUT is valid — the floor-plan editor's drag-save
        // sends nothing else — and an absent field keeps its stored value.
        let req = test::TestRequest::put()
            .uri(&format!("/api/cages/{placed}"))
            .set_json(serde_json::json!({ "pos_x": 480 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "a position-only PUT must be valid");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["pos_x"], 480);
        assert_eq!(body["data"]["pos_y"], 240, "an absent pos_y keeps its stored value");

        // An explicit null clears back to auto-layout.
        let req = test::TestRequest::put()
            .uri(&format!("/api/cages/{placed}"))
            .set_json(serde_json::json!({ "pos_x": serde_json::Value::Null }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["data"]["pos_x"].is_null(), "an explicit null clears the position");

        // A non-number position is a readable 422, never a 500.
        let resp = post(serde_json::json!({ "code": "CAGE-API-04", "name": "Bad Pos", "pos_x": "east" })).await;
        assert_eq!(resp.status(), 422, "a non-number pos_x must be a 422");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["message"].as_str().unwrap_or_default().contains("pos_x"));

        // ── DELETE -> 200, then 404s ──────────────────────────────────────
        let req = test::TestRequest::delete().uri(&format!("/api/cages/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "DELETE /api/cages/{{id}} must be reachable");

        let req = test::TestRequest::get().uri(&format!("/api/cages/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404);

        let req = test::TestRequest::delete().uri("/api/cages/999999").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "DELETE on an unknown cage must be a 404");
    }
}
