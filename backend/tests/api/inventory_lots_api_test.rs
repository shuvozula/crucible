//! Route-level tests for the cage-lot catalog API.
//!
//! Same reasoning as `inventory_items_api_test.rs`: these drive the real actix
//! router so every route is proven reachable, and so every validation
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
    use crucible_backend::services::{cage_service, inventory_items_service, inventory_lot_service};
    use sea_orm::ActiveValue;

    /// Cage fixture — the catalog under test hangs off these.
    fn fixture_cage(code: &str, name: &str) -> cages::ActiveModel {
        let now = Utc::now().naive_utc();
        cages::ActiveModel {
            id: ActiveValue::NotSet,
            code: ActiveValue::Set(code.to_string()),
            name: ActiveValue::Set(name.to_string()),
            pos_x: ActiveValue::Set(None),
            pos_y: ActiveValue::Set(None),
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

        // ── Floor-plan positions (m20261213_023) ─────────────────────────
        // The first lot was created without a position: NULL — the map's
        // auto-stack inside the cage handles it.
        let req = test::TestRequest::get().uri(&format!("/api/inventory-lots/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["data"]["pos_x"].is_null(), "a lot created without a position is NULL");

        // A POST round-trips a position.
        let resp = post(serde_json::json!({ "cage_id": cage.id, "lot_number": "LOT-API-POS", "pos_x": 24, "pos_y": 96 })).await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let placed = body["data"]["id"].as_i64().expect("POST should return the placed lot");
        assert_eq!(body["data"]["pos_x"], 24);
        assert_eq!(body["data"]["pos_y"], 96);

        // A position-only PUT is valid — the floor-plan editor's drag-save
        // sends nothing else — and an absent field keeps its stored value.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-lots/{placed}"))
            .set_json(serde_json::json!({ "pos_y": 144 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "a position-only PUT must be valid");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["pos_x"], 24, "an absent pos_x keeps its stored value");
        assert_eq!(body["data"]["pos_y"], 144);

        // An explicit null clears back to the auto-stack.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-lots/{placed}"))
            .set_json(serde_json::json!({ "pos_x": serde_json::Value::Null }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["data"]["pos_x"].is_null(), "an explicit null clears the position");

        // A non-number position is a readable 422, never a 500.
        let resp = post(serde_json::json!({ "cage_id": cage.id, "lot_number": "LOT-API-BAD", "pos_x": "east" })).await;
        assert_eq!(resp.status(), 422, "a non-number pos_x must be a 422");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["message"].as_str().unwrap_or_default().contains("pos_x"));

        // ── GET /{id}/items: many lot records may share one cage lot ─────
        // d025 maps each stocked asset to one bin, and a bin holds several
        // part numbers — so resolve a seeded bin through the ledger rather than
        // hardcoding a lot number the seed may rename again.
        // Asset half of the joined row dropped — this test only reads the ledger.
        let seeded_items: Vec<_> = inventory_items_service::get_all_inventory_items(db)
            .await
            .expect("Failed to list seeded lot records")
            .into_iter()
            .map(|(lot, _)| lot)
            .collect();
        let bin_id = seeded_items[0].inventory_lot_id.expect("d025 places every seeded lot record in a cage lot");
        let expected = seeded_items.iter().filter(|l| l.inventory_lot_id == Some(bin_id)).count();
        assert!(expected > 1, "the seed shares this bin between several part numbers");
        let seeded_lots = inventory_lot_service::get_all_inventory_lots(db).await.expect("Failed to list seeded cage lots");
        let tray = seeded_lots.iter().find(|l| l.id == bin_id).expect("the assignment points at a seeded cage lot");
        let req = test::TestRequest::get().uri(&format!("/api/inventory-lots/{}/items", tray.id)).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/inventory-lots/{{id}}/items must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let items = body["data"].as_array().expect("data should be an array");
        assert_eq!(items.len(), expected, "the route returns every record sharing the bin");
        assert!(
            items.iter().all(|r| r["asset_code"].as_str().is_some()),
            "rows carry asset identity, like GET /api/inventory-items"
        );

        // A lot nothing is assigned to answers an empty list, not a 404.
        let resp = post(serde_json::json!({ "cage_id": cage.id, "lot_number": "LOT-API-EMPTY" })).await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let empty_id = body["data"]["id"].as_i64().expect("POST should return the new lot");
        let req = test::TestRequest::get().uri(&format!("/api/inventory-lots/{empty_id}/items")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"].as_array().expect("data should be an array").len(), 0, "an unassigned cage lot holds no lot records");

        // An unknown lot is a 404, not an empty list.
        let req = test::TestRequest::get().uri("/api/inventory-lots/999999/items").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "items on an unknown lot must be a 404");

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
