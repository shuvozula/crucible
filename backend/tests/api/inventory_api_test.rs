//! Route-level tests for the inventory API.
//!
//! Service tests call `inventory_service::*` directly and therefore cannot see a
//! route-shadowing 405 — the bug class `assets_api_test.rs` documents at length
//! (registering the same path twice left only the first registration reachable,
//! so a DELETE silently answered `405 allow: GET, PUT`). These tests drive the
//! real actix router so all five methods are proven reachable.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod inventory_api_tests {
    use super::*;
    use actix_web::{test, web, App};
    use crucible_backend::models::{assets, assets::AssetStatus};
    use crucible_backend::services::{assets_service, inventory_service};
    use sea_orm::ActiveValue;
    use rust_decimal::Decimal;

    fn make_basic_active_model(asset_code: &str, name: &str) -> assets::ActiveModel {
        let now = Utc::now().naive_utc();
        assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set(asset_code.to_string()),
            name: ActiveValue::Set(name.to_string()),
            product_id: ActiveValue::NotSet,
            description: ActiveValue::NotSet,
            category: ActiveValue::NotSet,
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::NotSet,
            dimensions: ActiveValue::NotSet,
            status: ActiveValue::Set(AssetStatus::DesignDraft),
            procurement_type: Default::default(),
            vendor_id: ActiveValue::NotSet,
            version_id: ActiveValue::NotSet,
            cad_drawing: ActiveValue::NotSet,
            cad_drawing_filename: ActiveValue::NotSet,
            unit_cost: ActiveValue::NotSet,
            product_url: ActiveValue::NotSet,
            is_equipment: ActiveValue::NotSet,
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        }
    }

    /// Every method resolves, the list is enriched with asset identity, and a
    /// duplicate asset answers 422 rather than a 500 with a raw PG violation.
    #[rstest]
    #[tokio::test]
    async fn test_inventory_routes_resolve_and_enrich(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Priced so the list's cost enrichment — the detail view's panel — has
        // something to carry.
        let mut fixture = make_basic_active_model("INV-API-001", "Routed Widget");
        fixture.unit_cost = ActiveValue::Set(Some(Decimal::from(148)));
        let asset = assets_service::create_asset(db, &fixture)
            .await
            .expect("Failed to create asset fixture");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::inventory::config),
        )
        .await;

        // ── POST 201 ──────────────────────────────────────────────────────
        let req = test::TestRequest::post()
            .uri("/api/inventory")
            .set_json(serde_json::json!({ "asset_id": asset.id, "quantity": 7 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201, "POST /api/inventory must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let id = body["data"]["id"].as_i64().expect("POST should return the new row");
        assert_eq!(body["data"]["quantity"], 7);

        // ── POST duplicate asset -> 422, not a 500 ────────────────────────
        let req = test::TestRequest::post()
            .uri("/api/inventory")
            .set_json(serde_json::json!({ "asset_id": asset.id, "quantity": 8 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "a second row for one asset is a conflict, not a server error");

        // ── POST without asset_id -> 422 ──────────────────────────────────
        let req = test::TestRequest::post()
            .uri("/api/inventory")
            .set_json(serde_json::json!({ "quantity": 1 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "asset_id is required");

        // ── GET list -> 200, enriched with the asset's identity ───────────
        let req = test::TestRequest::get().uri("/api/inventory").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/inventory must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let row = body["data"]
            .as_array()
            .expect("data should be an array")
            .iter()
            .find(|r| r["id"].as_i64() == Some(id))
            .expect("the new row should be in the list");
        assert_eq!(row["asset_code"], "INV-API-001", "the list must carry asset identity");
        assert_eq!(row["asset_name"], "Routed Widget");
        assert_eq!(row["quantity"], 7);
        // The detail view's cost panel reads the asset value off this payload.
        let cost = match (row["rolled_up_cost"].as_str(), row["rolled_up_cost"].as_f64()) {
            (Some(s), _) => s.parse::<f64>().expect("decimal string"),
            (None, Some(n)) => n,
            _ => panic!("a priced asset must carry rolled_up_cost"),
        };
        assert!((cost - 148.0).abs() < 1e-6, "rolled_up_cost is the fixture's unit cost");
        assert_eq!(row["unpriced_count"], 0, "a priced purchased asset has nothing unpriced");

        // ── GET by id -> 200 ──────────────────────────────────────────────
        let req = test::TestRequest::get()
            .uri(&format!("/api/inventory/{id}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/inventory/{{id}} must be reachable");

        // ── PUT -> 200, counts only ───────────────────────────────────────
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory/{id}"))
            .set_json(serde_json::json!({ "quantity": 99, "quantity_allocated": 40 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "PUT /api/inventory/{{id}} must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["quantity"], 99);
        assert_eq!(body["data"]["quantity_allocated"], 40);
        assert_eq!(body["data"]["asset_id"], asset.id, "asset_id is immutable across an update");

        // ── PUT validation: 422, never a 500 ──────────────────────────────
        // Over-allocating is the double-booking `quantity_allocated` exists to
        // prevent, and omitting it must not silently release a reservation.
        for payload in [
            serde_json::json!({ "quantity": 5, "quantity_allocated": 9 }),
            serde_json::json!({ "quantity": 5 }),
            serde_json::json!({ "quantity_allocated": 1 }),
        ] {
            let req = test::TestRequest::put()
                .uri(&format!("/api/inventory/{id}"))
                .set_json(&payload)
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 422, "{payload} must be refused");
        }

        // ── DELETE -> 200 ─────────────────────────────────────────────────
        let req = test::TestRequest::delete()
            .uri(&format!("/api/inventory/{id}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "DELETE /api/inventory/{{id}} must be reachable");

        // ── 404s ──────────────────────────────────────────────────────────
        let req = test::TestRequest::get().uri("/api/inventory/999999").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404);

        let _ = inventory_service::get_all_inventory(db).await;
        let _ = assets_service::delete_asset(db, asset.id).await;
    }
}