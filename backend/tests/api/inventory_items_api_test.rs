//! Route-level tests for the lot-record API.
//!
//! Service tests call `inventory_items_service::*` directly and therefore cannot
//! see a route-shadowing 405 — the bug class `assets_api_test.rs` documents at
//! length. These drive the real actix router so all five methods are proven
//! reachable, and so every validation path is proven to answer 422 with a
//! readable message rather than a 500 carrying a driver error string.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod inventory_items_api_tests {
    use super::*;
    use actix_web::{test, web, App};
    use crucible_backend::models::{assets, assets::AssetStatus, cages, inventory_lots};
    use crucible_backend::services::{assets_service, cage_service, inventory_lot_service};
    use sea_orm::ActiveValue;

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

    /// Cage-lot fixtures for the assignment section — unique codes keep them
    /// clear of the catalog `d20261213_022` seeds.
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

    fn fixture_lot(cage_id: i32, lot_number: &str) -> inventory_lots::ActiveModel {
        let now = Utc::now().naive_utc();
        inventory_lots::ActiveModel {
            id: ActiveValue::NotSet,
            cage_id: ActiveValue::Set(cage_id),
            lot_number: ActiveValue::Set(lot_number.to_string()),
            pos_x: ActiveValue::Set(None),
            pos_y: ActiveValue::Set(None),
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        }
    }

    /// Every method resolves, the list is enriched with asset identity, and each
    /// validation path answers 422 rather than a 500.
    #[rstest]
    #[tokio::test]
    async fn test_inventory_item_routes_resolve_and_validate(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let asset = assets_service::create_asset(db, &make_basic_active_model("INV-ITEM-API-001", "Routed Lot"))
            .await
            .expect("Failed to create asset fixture");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::inventory_items::config),
        )
        .await;

        let post = |body: serde_json::Value| {
            let req = test::TestRequest::post().uri("/api/inventory-items").set_json(body).to_request();
            test::call_service(&app, req)
        };

        // ── POST 201 ──────────────────────────────────────────────────────
        let resp = post(serde_json::json!({
            "asset_id": asset.id,
            "quantity": 10,
            "quantity_allocated": 4,
            "license_plate_number": "PLT-API-001",
            "supplier_lot_number": "SUP-API-001",
            "serial_number": "SN-API-0001",
            "manufacture_date": "2026-06-01",
            "expiration_date": "2027-06-01",
        }))
        .await;
        assert_eq!(resp.status(), 201, "POST /api/inventory-items must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let id = body["data"]["id"].as_i64().expect("POST should return the new row");
        assert_eq!(body["data"]["quantity"], 10);
        assert_eq!(body["data"]["quantity_allocated"], 4);
        // A date-only body lands as midnight that day.
        assert!(
            body["data"]["manufacture_date"].as_str().unwrap_or_default().starts_with("2026-06-01"),
            "manufacture_date should be 2026-06-01T00:00:00, got {}",
            body["data"]["manufacture_date"]
        );

        // ── POST validation, each a 422 and not a 500 ─────────────────────
        let cases: Vec<(serde_json::Value, &str)> = vec![
            (serde_json::json!({ "quantity": 1 }), "asset_id is required"),
            (serde_json::json!({ "asset_id": asset.id, "quantity": -1 }), "negative quantity"),
            (serde_json::json!({ "asset_id": asset.id, "quantity": 5, "quantity_allocated": 9 }), "over-allocation is the double-booking this column exists to prevent"),
            (serde_json::json!({ "asset_id": asset.id, "quantity": 5, "manufacture_date": "not-a-date" }), "malformed date"),
            (serde_json::json!({ "asset_id": asset.id, "quantity": 5, "manufacture_date": "2027-01-01", "expiration_date": "2026-01-01" }), "expiry before manufacture"),
            (serde_json::json!({ "asset_id": asset.id, "quantity": 5, "parent_work_order_id": 999999 }), "unknown parent work order"),
            (serde_json::json!({ "asset_id": asset.id, "quantity": 5, "serial_number": "SN-API-0001" }), "serial already tracked"),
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

        // ── GET list -> 200, enriched with the asset's identity ───────────
        let req = test::TestRequest::get().uri("/api/inventory-items").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/inventory-items must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let row = body["data"]
            .as_array()
            .expect("data should be an array")
            .iter()
            .find(|r| r["id"].as_i64() == Some(id))
            .expect("the new lot should be in the list");
        assert_eq!(row["asset_code"], "INV-ITEM-API-001", "the list must carry asset identity");
        assert_eq!(row["asset_name"], "Routed Lot");
        assert_eq!(row["quantity_available"], 6, "available is derived: 10 on hand - 4 allocated");

        // ── GET by id -> 200 ──────────────────────────────────────────────
        let req = test::TestRequest::get().uri(&format!("/api/inventory-items/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/inventory-items/{{id}} must be reachable");

        // ── PUT -> 200, counts change and the asset does not ──────────────
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-items/{id}"))
            .set_json(serde_json::json!({
                "quantity": 30,
                "quantity_allocated": 12,
                "license_plate_number": "PLT-API-001",
                "serial_number": "SN-API-0001",
                "supplier_lot_number": "SUP-API-001",
                "expiration_date": "2028-06-01",
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "PUT /api/inventory-items/{{id}} must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["quantity"], 30);
        assert_eq!(body["data"]["quantity_allocated"], 12);
        assert_eq!(body["data"]["serial_number"], "SN-API-0001", "a PUT keeping its own serial must not trip the uniqueness check");

        // A PUT that omits `quantity_allocated` would silently release a
        // reservation, so it is refused rather than defaulted.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-items/{id}"))
            .set_json(serde_json::json!({ "quantity": 30 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "an omitted quantity_allocated must not default to zero");

        // ── Cage-lot assignment: many lot records per cage lot ───────────
        let cage = cage_service::create_cage(db, &fixture_cage("CAGE-API-01", "Routed Cage"))
            .await
            .expect("Failed to create cage fixture");
        let lot_a = inventory_lot_service::create_inventory_lot(db, &fixture_lot(cage.id, "LOT-API-CAGE-A"))
            .await
            .expect("Failed to create cage-lot fixture");
        let lot_b = inventory_lot_service::create_inventory_lot(db, &fixture_lot(cage.id, "LOT-API-CAGE-B"))
            .await
            .expect("Failed to create second cage-lot fixture");

        // PUT assigns the cage lot.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-items/{id}"))
            .set_json(serde_json::json!({
                "quantity": 30,
                "quantity_allocated": 12,
                "inventory_lot_id": lot_a.id,
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "PUT assigning a cage lot must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["inventory_lot_id"], lot_a.id);

        // PUT reassigns to a different cage lot.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-items/{id}"))
            .set_json(serde_json::json!({
                "quantity": 30,
                "quantity_allocated": 12,
                "inventory_lot_id": lot_b.id,
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["inventory_lot_id"], lot_b.id);

        // An unknown lot id is a 422, not a 500 carrying an FK violation.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-items/{id}"))
            .set_json(serde_json::json!({
                "quantity": 30,
                "quantity_allocated": 12,
                "inventory_lot_id": 999999,
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "an unknown cage lot must be a 422");

        // Many lot records may sit in one cage lot (`m20261214_024` dropped
        // the single-assignment index): a second record claiming the held lot
        // is accepted — it shares `lot_b` with the record above.
        let resp = post(serde_json::json!({
            "asset_id": asset.id,
            "quantity": 1,
            "inventory_lot_id": lot_b.id,
        }))
        .await;
        assert_eq!(resp.status(), 201, "a cage lot may hold many lot records");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["inventory_lot_id"], lot_b.id);

        // A PUT that omits the field unassigns — absent-means-null house
        // semantics, same as every other optional field on this route.
        let req = test::TestRequest::put()
            .uri(&format!("/api/inventory-items/{id}"))
            .set_json(serde_json::json!({ "quantity": 30, "quantity_allocated": 12 }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(
            body["data"]["inventory_lot_id"].is_null(),
            "an omitted inventory_lot_id must clear the assignment"
        );

        // A create can claim a cage lot directly — assignment is not exclusive.
        let resp = post(serde_json::json!({
            "asset_id": asset.id,
            "quantity": 2,
            "inventory_lot_id": lot_a.id,
        }))
        .await;
        assert_eq!(resp.status(), 201, "an unassigned cage lot can be claimed on create");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let second_id = body["data"]["id"].as_i64().expect("POST should return the new row");
        assert_eq!(body["data"]["inventory_lot_id"], lot_a.id);

        let resp = post(serde_json::json!({
            "asset_id": asset.id,
            "quantity": 2,
            "inventory_lot_id": 999999,
        }))
        .await;
        assert_eq!(resp.status(), 422, "an unknown cage lot on create must be a 422");

        let req = test::TestRequest::delete().uri(&format!("/api/inventory-items/{second_id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);

        // ── DELETE -> 200, then 404s ──────────────────────────────────────
        let req = test::TestRequest::delete().uri(&format!("/api/inventory-items/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "DELETE /api/inventory-items/{{id}} must be reachable");

        let req = test::TestRequest::get().uri("/api/inventory-items/999999").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404);

        let _ = assets_service::delete_asset(db, asset.id).await;
    }
}