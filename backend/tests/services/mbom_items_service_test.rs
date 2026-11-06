//! Integration tests for mbom_items_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;
use rust_decimal::Decimal;

#[cfg(test)]
mod mbom_items_service_tests {
    use super::*;
    use crucible_backend::models::mbom_items::ActiveModel;
    use crucible_backend::services::mbom_items_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_mbom_items(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let result = mbom_items_service::get_all_mbom_items(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_mbom_item_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let result = mbom_items_service::get_mbom_item_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_mbom_item(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let mut item_data = ActiveModel {
            id: ActiveValue::Set(1),
            mbom_id: ActiveValue::Set(1),
            component_asset_id: ActiveValue::Set(None),
            quantity: ActiveValue::Set(Decimal::from(10)),
            unit_of_measure: ActiveValue::Set(Some("units".to_string())),
            bom_level: ActiveValue::Set(0),
            sequence_number: ActiveValue::Set(Some(1)),
            notes: ActiveValue::Set(Some("Test MBOM item".to_string())),
        };

        let created = mbom_items_service::create_mbom_item(db, &item_data).await;
        assert!(created.is_ok());
        let item = created.unwrap();

        assert_eq!(item.mbom_id, 1);

        // Retrieve by ID
        let retrieved = mbom_items_service::get_mbom_item_by_id(db, item.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Update
        item_data.quantity = ActiveValue::Set(Decimal::from(15));
        item_data.unit_of_measure = ActiveValue::Set(Some("pieces".to_string()));

        let updated = mbom_items_service::update_mbom_item(db, item.id, &item_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Delete
        let deleted = mbom_items_service::delete_mbom_item(db, item.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
