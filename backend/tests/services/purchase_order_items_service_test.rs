//! Integration tests for purchase_order_items_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;
use rust_decimal::Decimal;

#[cfg(test)]
mod purchase_order_items_service_tests {
    use super::*;
    use crucible_backend::models::purchase_order_items::ActiveModel;
    use crucible_backend::services::purchase_order_items_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_purchase_order_items(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let result = purchase_order_items_service::get_all_purchase_order_items(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_purchase_order_item_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let result = purchase_order_items_service::get_purchase_order_item_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_purchase_order_item(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let mut item_data = ActiveModel {
            id: ActiveValue::Set(1),
            purchase_order_id: ActiveValue::Set(1),
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(None),
            quantity: ActiveValue::Set(Decimal::from(10)),
            unit_price: ActiveValue::Set(Decimal::from(50)),
            total_price: ActiveValue::Set(Decimal::from(500)),
            delivery_date: ActiveValue::Set(None),
            notes: ActiveValue::Set(Some("Test purchase order item".to_string())),
        };

        let created = purchase_order_items_service::create_purchase_order_item(db, &item_data).await;
        assert!(created.is_ok());
        let item = created.unwrap();

        assert_eq!(item.purchase_order_id, 1);

        // Retrieve by ID
        let retrieved = purchase_order_items_service::get_purchase_order_item_by_id(db, item.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Update
        item_data.quantity = ActiveValue::Set(Decimal::from(15));
        item_data.unit_price = ActiveValue::Set(Decimal::from(60));
        item_data.total_price = ActiveValue::Set(Decimal::from(900));

        let updated = purchase_order_items_service::update_purchase_order_item(db, item.id, &item_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Delete
        let deleted = purchase_order_items_service::delete_purchase_order_item(db, item.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
