//! Integration tests for mbom_items_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use rstest::*;
use crate::common::{test_db, TestDb};
use rust_decimal::Decimal;

#[cfg(test)]
mod mbom_items_service_tests {
    use super::*;
    use crucible_backend::models::{assets, mbom_items, mboms};
    use crucible_backend::services::mbom_items_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_mbom_items(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = mbom_items_service::get_all_mbom_items(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_mbom_item_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = mbom_items_service::get_mbom_item_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_mbom_item(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `mbom_items::Model`
        let mut model = mbom_items::Model {
            id: 1,
            mbom_id: 1,
            component_asset_id: None,
            quantity: Decimal::from(10),
            unit_of_measure: Some("units".to_string()),
            bom_level: 0,
            sequence_number: Some(1),
            notes: Some("Test MBOM item".to_string()),
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id`
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;

        let item = mbom_items_service::create_mbom_item(db, &active_model)
            .await
            .expect("Failed to create MBOM item");
        assert_eq!(item.mbom_id, 1);
        assert_eq!(item.quantity, Decimal::from(10));

        // 3. Exercise both `Related` implementations in `models/mbom_items.rs`
        assert!(item.find_related(mboms::Entity).all(db).await.unwrap().is_empty());
        assert!(item.find_related(assets::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = mbom_items_service::get_mbom_item_by_id(db, item.id)
            .await
            .expect("Failed to retrieve MBOM item");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = item.id;
        model.quantity = Decimal::from(15);
        model.unit_of_measure = Some("pieces".to_string());

        let mut update_active = model.clone().into_active_model();
        update_active.quantity = ActiveValue::Set(model.quantity);
        update_active.unit_of_measure = ActiveValue::Set(model.unit_of_measure);

        let updated = mbom_items_service::update_mbom_item(db, item.id, &update_active)
            .await
            .expect("Failed to update MBOM item");
        assert!(updated.is_some());
        let updated_item = updated.unwrap();
        assert_eq!(updated_item.quantity, Decimal::from(15));
        assert_eq!(updated_item.unit_of_measure, Some("pieces".to_string()));

        // 6. Delete the MBOM item
        let deleted = mbom_items_service::delete_mbom_item(db, item.id)
            .await
            .expect("Failed to delete MBOM item");
        assert!(deleted);
    }
}
