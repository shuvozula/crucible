//! Route-level tests for the cage-lot catalog API.
//!
//! Same reasoning as `inventory_items_api_test.rs`: these drive the real actix
//! router so all five methods are proven reachable, and so every validation
//! path answers 422/404 readably rather than a 500 carrying a driver error
//! string. The (cage, lot_number) uniqueness check is proven in both directions:
//! a duplicate pair is refused, the same number in a different cage is fine.

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod inventory_lots_api_tests {
    use super::*;
    use actix_web::{test, web, App};
    use chrono::Utc;
    use crucible_backend::models::cages;
    use crucible_backend::services::{cage_service, inventory_lot_service};
    use sea_orm::ActiveValue;

    /// Cage fixture — the catalog under test hangs off these.
    fn fixture_cage(code: &str, name: &str) -> cages::ActiveModel {
        let now = Utc::now().naive_utc();
        cages::ActiveModel {
            id: ActiveValue::NotSet,
            code: ActiveValue::Set(code.to_string()),
            name: ActiveValue::Set(name.to_string()),
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        }
    }

    #[rstest]
    #[tokio::test]
    async fn test_inventory_lot_routes_resolve_and_validate(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let cage = cage_service::create_cage(db, &fixture_cage("CAGE-LOT-API-1", "Lot Cage"))
            .await
            .expect("Failed to create cage fixture");
        let other = cage_service::create_cage(db, &fixture_cage("CAGE-LOT-API-2", "Other Cage"))
            .await
            .expect("Failed to create second cage fixture");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::inventory_lots::config),
        )
        .await;

        let post = |body: serde_json::Value| {
            let req = test::TestRequest::post().uri("/api/inventory-lots").set_json(body).to_request();
            test::call_service(&app, req)
        };

        // ── POST 201 ──────────────────────────────────────────────────────
        let resp = post(serde_json::json!({ "cage_id": cage.id, "lot_number": "LOT-API-001" })).await;
        assert_eq!(resp.status(), 201, "POST /api/inventory-lots must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let id = body["data"]["id"].as_i64().expect("POST should return the new lot");
        assert_eq!(body["data"]["lot_number"], "LOT-API-001");

        // ── POST validation, each a 422 and not a 500 ─────────────────────
        let cases: Vec<(serde_json::Value, &str)> = vec![
            (serde_json::json!({ "cage_id": 999999, "lot_number": "LOT-API-002" }), "unknown cage"),
            (serde_json::json!({ "lot_number": "LOT-API-002" }), "cage_id is required"),
            (serde_json::json!({ "cage_id": cage.id }), "lot_number is required"),
            (serde_json::json!({ "cage_id": cage.id, "lot_number": "LOT-API-001" }), "duplicate (cage, number) pair"),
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

        // The same number in a *different* cage is fine — uniqueness is per cage.
        let resp = post(serde_json::json!({ "cage_id": other.id, "lot_number": "LOT-API-001" })).await;
        assert_eq!(resp.status(), 201, "a lot number may repeat across cages");
        let _: serde_json::Value = test::read_body_json(resp).await;

        // ── GET list -> 200, enriched with cage identity ──────────────────
        let req = test::TestRequest::get().uri("/api/inventory-lots").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/inventory-lots must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let row = body["data"]
            .as_array()
            .expect("data should be an array")
            .iter()
            .find(|r| r["id"].as_i64() == Some(id))
            .expect("the new lot should be in the list");
        assert_eq!(row["cage_code"], "CAGE-LOT-API-1", "the list must carry cage identity");
        assert_eq!(row["cage_name"], "Lot Cage");

        // ── GET by id -> 200 ──────────────────────────────────────────────
        let req = test::TestRequest::get().uri(&format!("/api/inventory-lots/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/inventory-lots/{{id}} must be reachable");

        // ── PUT -> 200: rename, move between cages, keep-own ──────────────
        // Rename only (merge semantics: the cage is kept).
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-lots/{id}"))
            .set_json(serde_json::json!({ "lot_number": "LOT-API-001R" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "PUT /api/inventory-lots/{{id}} must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["lot_number"], "LOT-API-001R");
        assert_eq!(body["data"]["cage_id"], cage.id, "an absent cage_id keeps its stored value");

        // Move to the other cage — the pair is free there, so this lands.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-lots/{id}"))
            .set_json(serde_json::json!({ "cage_id": other.id }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "moving a lot between cages must be reachable");

        // A move onto an occupied pair is a 422 — re-validated excluding self.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-lots/{id}"))
            .set_json(serde_json::json!({ "cage_id": other.id, "lot_number": "LOT-API-001" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "a move onto an occupied (cage, number) pair must be a 422");

        // A PUT keeping its own pair does not trip the uniqueness check.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-lots/{id}"))
            .set_json(serde_json::json!({ "cage_id": other.id, "lot_number": "LOT-API-001R" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "a PUT keeping its own pair must not trip the uniqueness check");

        let req = test::TestRequest::put()
            .uri("/api/inventory-lots/999999")
            .set_json(serde_json::json!({ "lot_number": "Ghost" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "PUT on an unknown lot must be a 404");

        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-lots/{id}"))
            .set_json(serde_json::json!({}))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "an empty PUT body must not pass silently");

        // ── DELETE -> 200, then 404s ──────────────────────────────────────
        let req = test::TestRequest::delete().uri(&format!("/api/inventory-lots/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "DELETE /api/inventory-lots/{{id}} must be reachable");

        let req = test::TestRequest::get().uri(&format!("/api/inventory-lots/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404);

        let req = test::TestRequest::delete().uri("/api/inventory-lots/999999").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "DELETE on an unknown lot must be a 404");
    }
}
