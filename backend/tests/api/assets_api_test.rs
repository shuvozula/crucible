//! Integration tests for the assets API layer (service-level tests)
//!
//! Tests all create asset scenarios that the API POST handler exercises:
//! full payload, missing optional fields, optional status, minimal payload,
//! product_id, float weight, empty optional strings, design_under_review/obsolete_design statuses.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;
use std::str::FromStr;

#[cfg(test)]
mod assets_api_tests {
    use super::*;
    use crucible_backend::models::{assets, assets::AssetStatus};
    use crucible_backend::services::assets_service;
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

    /// Test full payload: all optional fields provided
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_full_payload(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let active_model = assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set("FULL-001".to_string()),
            name: ActiveValue::Set("Full Asset".to_string()),
            product_id: ActiveValue::Set(Some(42)),
            description: ActiveValue::Set(Some("A fully populated test asset".to_string())),
            category: ActiveValue::Set(Some("Manufacturing".to_string())),
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::Set(Some(rust_decimal::Decimal::from_str("1500.75").unwrap())),
            dimensions: ActiveValue::Set(Some("1200x800x1500mm".to_string())),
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
        };

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create fully populated asset");
        assert_eq!(asset.asset_code, "FULL-001");
        assert_eq!(asset.product_id, Some(42));
        assert_eq!(asset.category, Some("Manufacturing".to_string()));
        assert_eq!(asset.unit_of_measure_id, 1);
        assert_eq!(asset.weight, Some(rust_decimal::Decimal::from_str("1500.75").unwrap()));
        assert_eq!(asset.dimensions, Some("1200x800x1500mm".to_string()));
        assert_eq!(asset.status, AssetStatus::DesignDraft);

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test missing optional fields: none provided, all should be None
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_optional_fields_missing(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let active_model = make_basic_active_model("MINIMAL-001", "Minimal Asset");

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create minimal asset");
        assert_eq!(asset.asset_code, "MINIMAL-001");
        assert_eq!(asset.name, "Minimal Asset");
        assert_eq!(asset.status, AssetStatus::DesignDraft);
        assert!(asset.product_id.is_none());
        assert!(asset.description.is_none());
        assert!(asset.category.is_none());
        assert_eq!(asset.unit_of_measure_id, 1);
        assert!(asset.weight.is_none());
        assert!(asset.dimensions.is_none());

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test design_under_review status
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_design_under_review_status(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let active_model = assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set("INACTIVE-001".to_string()),
            name: ActiveValue::Set("Retired Equipment".to_string()),
            product_id: ActiveValue::NotSet,
            description: ActiveValue::NotSet,
            category: ActiveValue::NotSet,
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::NotSet,
            dimensions: ActiveValue::NotSet,
            status: ActiveValue::Set(AssetStatus::DesignUnderReview),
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
        };

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create design_under_review asset");
        assert_eq!(asset.status, AssetStatus::DesignUnderReview);

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test obsolete_design status
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_obsolete_design_status(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let active_model = assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set("DISC-001".to_string()),
            name: ActiveValue::Set("Discontinued Model".to_string()),
            product_id: ActiveValue::NotSet,
            description: ActiveValue::NotSet,
            category: ActiveValue::NotSet,
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::NotSet,
            dimensions: ActiveValue::NotSet,
            status: ActiveValue::Set(AssetStatus::ObsoleteDesign),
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
        };

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create obsolete_design asset");
        assert_eq!(asset.status, AssetStatus::ObsoleteDesign);

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test with product_id linking
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_with_product_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let active_model = assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set("LINKED-001".to_string()),
            name: ActiveValue::Set("Product-Linked Asset".to_string()),
            product_id: ActiveValue::Set(Some(42)),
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
        };

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create product-linked asset");
        assert_eq!(asset.product_id, Some(42));

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test with decimal weight
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_with_decimal_weight(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let active_model = assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set("WEIGHTED-001".to_string()),
            name: ActiveValue::Set("Heavy Machinery".to_string()),
            product_id: ActiveValue::NotSet,
            description: ActiveValue::NotSet,
            category: ActiveValue::NotSet,
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::Set(Some(rust_decimal::Decimal::from_str("2500.75").unwrap())),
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
        };

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create asset with decimal weight");
        assert_eq!(asset.weight, Some(rust_decimal::Decimal::from_str("2500.75").unwrap()));

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test with empty string optional fields (stored as empty, not None)
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_with_empty_optional_strings(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let active_model = assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set("EMPTY-001".to_string()),
            name: ActiveValue::Set("Asset With Empty Strings".to_string()),
            product_id: ActiveValue::NotSet,
            description: ActiveValue::Set(Some("".to_string())),
            category: ActiveValue::Set(Some("".to_string())),
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::NotSet,
            dimensions: ActiveValue::Set(Some("".to_string())),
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
        };

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create asset with empty optional strings");
        // Empty strings are stored as-is (not converted to None)
        assert_eq!(asset.category, Some("".to_string()));
        assert_eq!(asset.description, Some("".to_string()));
        assert_eq!(asset.unit_of_measure_id, 1);
        assert_eq!(asset.dimensions, Some("".to_string()));

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test creating assets with only required fields (the minimal create case)
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_only_required_fields(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let active_model = make_basic_active_model("REQUIRES-001", "Required Only");

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create asset with only required fields");
        assert_eq!(asset.asset_code, "REQUIRES-001");
        assert_eq!(asset.name, "Required Only");
        assert_eq!(asset.status, AssetStatus::DesignDraft);
        // All optional fields are None
        assert!(asset.product_id.is_none());
        assert!(asset.category.is_none());
        assert!(asset.description.is_none());
        assert_eq!(asset.unit_of_measure_id, 1);
        assert!(asset.weight.is_none());
        assert!(asset.dimensions.is_none());

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test that get_all returns the created asset (verifying the full CREATE -> GET cycle)
    #[rstest]
    #[tokio::test]
    async fn test_create_then_get_all_assets(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let active_model = make_basic_active_model("GETALL-001", "Asset For GetAll");

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create asset");

        let all_assets = assets_service::get_all_assets(db).await.expect("Failed to get all assets");
        assert!(all_assets.iter().any(|a| a.asset_code == "GETALL-001"));

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test that get_asset_by_id returns the created asset (verifying CREATE -> GET by ID)
    #[rstest]
    #[tokio::test]
    async fn test_create_then_get_asset_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let active_model = make_basic_active_model("GETID-001", "Asset For GetById");

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create asset");

        let retrieved = assets_service::get_asset_by_id(db, asset.id).await
            .expect("Failed to get asset by id");
        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.asset_code, "GETID-001");
        assert_eq!(retrieved.name, "Asset For GetById");

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Add-Asset wizard (Make flow): CAD drawing blob round-trips through the
    /// create + get_asset_drawing path, and the Buy-flow fields persist.
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_with_wizard_fields(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let drawing_bytes: Vec<u8> = b"fake-cad-drawing-payload".to_vec();
        let active_model = assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set("WIZARD-001".to_string()),
            name: ActiveValue::Set("Wizard Asset".to_string()),
            product_id: ActiveValue::NotSet,
            description: ActiveValue::NotSet,
            category: ActiveValue::Set(Some("part_design".to_string())),
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::Set(Some(rust_decimal::Decimal::from_str("2.5").unwrap())),
            dimensions: ActiveValue::Set(Some("10x20x30mm".to_string())),
            status: ActiveValue::Set(AssetStatus::DesignDraft),
            procurement_type: ActiveValue::Set(assets::ProcurementType::Buy),
            vendor_id: ActiveValue::NotSet,
            version_id: ActiveValue::NotSet,
            cad_drawing: ActiveValue::Set(Some(drawing_bytes.clone())),
            cad_drawing_filename: ActiveValue::Set(Some("bracket.step".to_string())),
            unit_cost: ActiveValue::Set(Some(rust_decimal::Decimal::from_str("12.99").unwrap())),
            product_url: ActiveValue::Set(Some("https://www.mcmaster.com/91299A123".to_string())),
            is_equipment: ActiveValue::NotSet,
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        };

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create asset with wizard fields");

        assert_eq!(asset.cad_drawing_filename, Some("bracket.step".to_string()));
        assert_eq!(
            asset.unit_cost,
            Some(rust_decimal::Decimal::from_str("12.99").unwrap())
        );
        assert_eq!(
            asset.product_url,
            Some("https://www.mcmaster.com/91299A123".to_string())
        );

        // The blob is retrievable through the dedicated drawing accessor.
        let drawing = assets_service::get_asset_drawing(db, asset.id)
            .await
            .expect("Failed to fetch asset drawing");
        assert!(drawing.is_some());
        let (bytes, filename) = drawing.unwrap();
        assert_eq!(bytes, drawing_bytes);
        assert_eq!(filename, "bracket.step");

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// An asset without a CAD drawing reports None from get_asset_drawing,
    /// and a missing asset id also reports None (drives the 404 responses).
    #[rstest]
    #[tokio::test]
    async fn test_get_asset_drawing_absent(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let active_model = make_basic_active_model("NODRAW-001", "Asset Without Drawing");
        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create asset");

        let drawing = assets_service::get_asset_drawing(db, asset.id)
            .await
            .expect("Failed to fetch drawing for asset without one");
        assert!(drawing.is_none());

        // Non-existent id -> None as well.
        let missing = assets_service::get_asset_drawing(db, 2_147_000_000)
            .await
            .expect("Query for missing asset should succeed");
        assert!(missing.is_none());

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// Test that all_statuses returns 14 unique manufacturing statuses
    #[rstest]
    #[test]
    fn test_all_statuses_returns_14_statuses() {
        let statuses = assets::all_statuses();
        assert_eq!(statuses.len(), 14);

        // Verify expected keys are present
        let keys: Vec<&str> = statuses.iter().map(|(k, _)| k.as_str()).collect();
        assert!(keys.contains(&"design_draft"));
        assert!(keys.contains(&"completed"));
        assert!(keys.contains(&"non_conformance"));
        assert!(keys.contains(&"work_in_progress"));

        // Verify no duplicate keys
        let unique: std::collections::HashSet<&str> = keys.iter().copied().collect();
        assert_eq!(unique.len(), 14);

        // Verify labels are non-empty
        let labels: Vec<&str> = statuses.iter().map(|(_, l)| l.as_str()).collect();
        assert!(labels.iter().all(|l| !l.is_empty()));
    }

    /// Short bubble labels are backend-owned: mapped keys plus a first-word
    /// fallback for everything else.
    #[rstest]
    #[test]
    fn test_status_and_category_short_labels() {
        assert_eq!(assets::status_short("design_under_review"), "In Review");
        assert_eq!(assets::status_short("released_as_prototype"), "Prototype");
        assert_eq!(assets::status_short("completed"), "Completed");
        assert_eq!(assets::status_short("non_conformance"), "Non-Conformance");
        assert_eq!(assets::category_short("part_design"), "Design");
        assert_eq!(assets::category_short("order_serialization"), "Serialization");
        assert_eq!(assets::category_short("production"), "Production");
    }

    /// Regression test for `DELETE /api/assets/{id}`.
    ///
    /// The route used to be registered a *third* time on the same
    /// `/api/assets/{id}` path — after `.route("{id}", get)` and
    /// `.service(resource("{id}").route(put))`. actix only kept the first
    /// registrations reachable, so a DELETE fell through to the resource's
    /// default handler and was answered with `405 Method Not Allowed`
    /// (`allow: GET, PUT`). The service-level tests below call
    /// `assets_service::delete_asset` directly, so they never exercised the
    /// route and the breakage went unnoticed.
    #[rstest]
    #[tokio::test]
    async fn test_delete_asset_http_route(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let asset = assets_service::create_asset(db, &make_basic_active_model("DEL-ROUTE-001", "Delete Route Asset"))
            .await
            .expect("Failed to create asset for delete-route test");

        let app = actix_web::test::init_service(
            actix_web::App::new()
                .app_data(actix_web::web::Data::new(db.clone()))
                .configure(crucible_backend::api::assets::config),
        )
        .await;

        // DELETE on an existing asset succeeds ...
        let req = actix_web::test::TestRequest::delete()
            .uri(&format!("/api/assets/{}", asset.id))
            .to_request();
        let resp = actix_web::test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);

        // ... and the row is really gone.
        let still_there = assets_service::get_asset_by_id(db, asset.id)
            .await
            .expect("Query for deleted asset failed");
        assert!(still_there.is_none(), "asset should have been removed from the database");

        // DELETE on an unknown id is a 404, never a 405.
        let req = actix_web::test::TestRequest::delete()
            .uri("/api/assets/2147000000")
            .to_request();
        let resp = actix_web::test::call_service(&app, req).await;
        assert_eq!(
            resp.status(),
            actix_web::http::StatusCode::NOT_FOUND,
            "unknown asset id must 404, not 405"
        );
    }

    /// Regression test for static asset routes being shadowed by `/api/assets/{id}`.
    ///
    /// actix matches routes in registration order, so registering
    /// `/api/assets/categories` *after* `/api/assets/{id}` let the wildcard win:
    /// the `i32` extractor rejected the literal with
    /// `can not parse "categories" to a i32` and the lookup endpoints 404'd.
    #[rstest]
    #[tokio::test]
    async fn test_static_asset_routes_are_not_shadowed_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let app = actix_web::test::init_service(
            actix_web::App::new()
                .app_data(actix_web::web::Data::new(test_db.db.clone()))
                .configure(crucible_backend::api::assets::config),
        )
        .await;

        for path in [
            "/api/assets/categories",
            "/api/assets/statuses",
            "/api/assets/procurement-types",
        ] {
            let req = actix_web::test::TestRequest::get().uri(path).to_request();
            let resp = actix_web::test::call_service(&app, req).await;
            assert_eq!(
                resp.status(),
                actix_web::http::StatusCode::OK,
                "{path} must not be shadowed by the /api/assets/{{id}} wildcard"
            );
        }
    }

    /// Decision 6 (spec 2026-12-24): `POST /api/assets` reads `is_equipment`
    /// from the body, so a machine type outside the 31 seeded ones can be
    /// registered and then given instances on the Equipment page. The column
    /// used to be hard-coded `ActiveValue::NotSet`, which stored `false`
    /// whatever the body asked for.
    #[rstest]
    #[tokio::test]
    async fn test_create_asset_accepts_is_equipment(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let app = actix_web::test::init_service(
            actix_web::App::new()
                .app_data(actix_web::web::Data::new(db.clone()))
                .configure(crucible_backend::api::assets::config),
        )
        .await;

        let req = actix_web::test::TestRequest::post()
            .uri("/api/assets")
            .set_json(serde_json::json!({
                "asset_code": "EQ-TAG-001",
                "name": "Registered Machine Type",
                "unitOfMeasureId": 1,
                "isEquipment": true,
            }))
            .to_request();
        let resp = actix_web::test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::CREATED);
        // The create response is the raw model — snake_case, unlike every GET.
        let body: serde_json::Value = actix_web::test::read_body_json(resp).await;
        assert_eq!(body["data"]["is_equipment"], serde_json::json!(true));

        let id = body["data"]["id"].as_i64().expect("created asset id") as i32;
        let asset = assets_service::get_asset_by_id(db, id)
            .await
            .expect("fetch created asset")
            .expect("created asset row");
        assert!(asset.is_equipment, "the tag must survive the round trip");

        let _ = assets_service::delete_asset(db, id).await;
    }
}
