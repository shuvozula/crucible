//! Integration tests for assets_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use chrono::Utc;
use crate::common::{test_db, TestDb};
use std::str::FromStr;

#[cfg(test)]
mod assets_service_tests {
    use super::*;
    use crucible_backend::models::{assets, assets::{AssetStatus, ProcurementType}, xboms, products, work_orders};
    use crucible_backend::services::assets_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_assets(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = assets_service::get_all_assets(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_asset_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = assets_service::get_asset_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_asset(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let mut model = assets::Model {
            id: 1,
            asset_code: "ASSET-001".to_string(),
            name: "Test Asset".to_string(),
            product_id: None,
            description: Some("This is a test asset".to_string()),
            category: Some("Category A".to_string()),
            unit_of_measure_id: 1,
            weight: None,
            dimensions: None,
            status: AssetStatus::DesignDraft,
            procurement_type: ProcurementType::Make,
            vendor_id: None,
            version_id: None,
            cad_drawing: None,
            cad_drawing_filename: None,
            unit_cost: None,
            product_url: None,
            is_equipment: false,
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` using `IntoActiveModel`
        let mut active_model = model.clone().into_active_model();
        // Let Postgres assign the primary key / timestamps if auto-generated:
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create Asset");
        assert_eq!(asset.asset_code, "ASSET-001");
        assert_eq!(asset.name, "Test Asset");
        assert_eq!(asset.status, AssetStatus::DesignDraft);

        // 3. Exercise all 3 `Model` relations (covers `Related::to()` inside `models/assets.rs`)
        assert!(asset.find_related(xboms::Entity).all(db).await.unwrap().is_empty());
        assert!(asset.find_related(work_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(asset.find_related(products::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve `assets::Model` by ID
        let retrieved = assets_service::get_asset_by_id(db, asset.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // 5. Mutate the `assets::Model` and convert to `ActiveModel` for update
        model.id = asset.id;
        model.name = "Updated Asset".to_string();
        model.description = Some("Updated description".to_string());
        model.status = AssetStatus::DesignUnderReview;
        model.category = Some("Updated Category".to_string());
        model.unit_of_measure_id = 1;
        model.weight = Some(rust_decimal::Decimal::from_str("999.99").unwrap());

        // Clone model before into_active_model so model is still usable for step 6
        let mut update_active = model.clone().into_active_model();
        update_active.name = ActiveValue::Set(model.name);
        update_active.description = ActiveValue::Set(model.description);
        update_active.status = ActiveValue::Set(model.status);
        update_active.category = ActiveValue::Set(model.category);
        update_active.unit_of_measure_id = ActiveValue::NotSet;
        update_active.weight = ActiveValue::Set(model.weight);

        let updated = assets_service::update_asset(db, asset.id, &update_active).await;
        assert!(updated.is_ok());
        let updated_asset = updated.unwrap().unwrap();
        assert_eq!(updated_asset.name, "Updated Asset");
        assert_eq!(updated_asset.status, AssetStatus::DesignUnderReview);
        assert_eq!(updated_asset.category, Some("Updated Category".to_string()));
        assert_eq!(updated_asset.unit_of_measure_id, 1);
        assert_eq!(updated_asset.weight, Some(rust_decimal::Decimal::from_str("999.99").unwrap()));

        // 6. Test edge case: update with empty strings + update dimensions
        let empty_model = assets::Model {
            id: updated_asset.id,
            asset_code: "UPDATED-001".to_string(),
            name: "".to_string(),
            product_id: Some(updated_asset.product_id.unwrap_or(0)),
            description: Some("".to_string()),
            category: Some("".to_string()),
            unit_of_measure_id: 1,
            weight: updated_asset.weight,
            dimensions: Some("updated dimensions".to_string()),
            status: AssetStatus::DesignDraft,
            procurement_type: ProcurementType::Make,
            vendor_id: None,
            version_id: None,
            cad_drawing: None,
            cad_drawing_filename: None,
            unit_cost: None,
            product_url: None,
            is_equipment: false,
            created_at: updated_asset.created_at,
            updated_at: updated_asset.updated_at,
        };

        let mut update_active_empty = empty_model.into_active_model();
        update_active_empty.name = ActiveValue::Set("".to_string());
        update_active_empty.description = ActiveValue::Set(Some("".to_string()));
        update_active_empty.dimensions = ActiveValue::Set(Some("updated dimensions".to_string()));

        let updated_empty = assets_service::update_asset(db, asset.id, &update_active_empty).await;
        assert!(updated_empty.is_ok());
        let updated_empty_asset = updated_empty.unwrap().unwrap();
        assert_eq!(updated_empty_asset.name, "");
        assert_eq!(updated_empty_asset.description, Some("".to_string()));
        assert_eq!(updated_empty_asset.dimensions, Some("updated dimensions".to_string()));

        // 7. Test update on non-existent ID returns Ok(None)
        let missing_update = assets_service::update_asset(db, 999999, &update_active).await;
        assert!(missing_update.is_ok());
        assert!(missing_update.unwrap().is_none());

        // 8. Delete the asset
        let deleted = assets_service::delete_asset(db, asset.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_asset_with_only_required_fields(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Asset with only required fields: asset_code, name, status
        let now = Utc::now().naive_utc();
        let active_model = assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set("MINIMAL-001".to_string()),
            name: ActiveValue::Set("Minimal Asset".to_string()),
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
        };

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

        // Clean up
        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_asset_with_empty_optional_strings(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Asset with explicit empty strings for optional fields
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
        assert_eq!(asset.asset_code, "EMPTY-001");
        // Empty strings are stored as-is (not converted to None)
        assert_eq!(asset.category, Some("".to_string()));
        assert_eq!(asset.description, Some("".to_string()));
        assert_eq!(asset.unit_of_measure_id, 1);
        assert_eq!(asset.dimensions, Some("".to_string()));

        // Clean up
        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_asset_with_all_optional_fields(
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
        assert_eq!(asset.description, Some("A fully populated test asset".to_string()));
        assert_eq!(asset.category, Some("Manufacturing".to_string()));
        assert_eq!(asset.unit_of_measure_id, 1);
        assert_eq!(asset.weight, Some(rust_decimal::Decimal::from_str("1500.75").unwrap()));
        assert_eq!(asset.dimensions, Some("1200x800x1500mm".to_string()));
        assert_eq!(asset.status, AssetStatus::DesignDraft);

        // Clean up
        let _ = assets_service::delete_asset(db, asset.id).await;
    }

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

        // Clean up
        let _ = assets_service::delete_asset(db, asset.id).await;
    }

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

        // Clean up
        let _ = assets_service::delete_asset(db, asset.id).await;
    }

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

        // Clean up
        let _ = assets_service::delete_asset(db, asset.id).await;
    }
}
