//! Integration tests for purchase_order_items_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::{test_db, TestDb};
use rust_decimal::Decimal;
use chrono::Utc;

#[cfg(test)]
mod purchase_order_items_service_tests {
    use super::*;
    use crucible_backend::models::{purchase_order_items, purchase_orders, products, assets};
    use crucible_backend::services::purchase_order_items_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_purchase_order_items(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = purchase_order_items_service::get_all_purchase_order_items(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_purchase_order_item_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = purchase_order_items_service::get_purchase_order_item_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_purchase_order_item(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `purchase_order_items::Model`
        let mut model = purchase_order_items::Model {
            id: 1,
            purchase_order_id: 1,
            product_id: None,
            asset_id: None,
            quantity: Decimal::from(10),
            unit_price: Decimal::from(50),
            total_price: Decimal::from(500),
            delivery_date: None,
            notes: Some("Test purchase order item".to_string()),
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id`
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;

        let item = purchase_order_items_service::create_purchase_order_item(db, &active_model)
            .await
            .expect("Failed to create purchase order item");
        assert_eq!(item.purchase_order_id, 1);
        assert_eq!(item.quantity, Decimal::from(10));

        // 3. Exercise all `Related` implementations in `models/purchase_order_items.rs`
        assert!(item.find_related(purchase_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(item.find_related(products::Entity).all(db).await.unwrap().is_empty());
        assert!(item.find_related(assets::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = purchase_order_items_service::get_purchase_order_item_by_id(db, item.id)
            .await
            .expect("Failed to retrieve purchase order item");
        assert!(retrieved.is_some());

        // 5. Test updating all fields with Some values
        model.id = item.id;
        model.purchase_order_id = 2;
        model.asset_id = Some(5);
        model.quantity = Decimal::from(15);
        model.unit_price = Decimal::from(60);
        model.total_price = Decimal::from(900);
        model.delivery_date = Some(Utc::now().date_naive());
        model.notes = Some("Updated purchase order item".to_string());

        let mut update_active = model.clone().into_active_model();
        update_active.purchase_order_id = ActiveValue::Set(model.purchase_order_id);
        update_active.asset_id = ActiveValue::Set(model.asset_id);
        update_active.quantity = ActiveValue::Set(model.quantity);
        update_active.unit_price = ActiveValue::Set(model.unit_price);
        update_active.total_price = ActiveValue::Set(model.total_price);
        update_active.delivery_date = ActiveValue::Set(model.delivery_date);
        update_active.notes = ActiveValue::Set(model.notes);

        let updated = purchase_order_items_service::update_purchase_order_item(db, item.id, &update_active)
            .await
            .expect("Failed to update purchase order item");
        assert!(updated.is_some());
        let updated_item = updated.unwrap();
        assert_eq!(updated_item.purchase_order_id, 2);
        assert_eq!(updated_item.asset_id, Some(5));
        assert_eq!(updated_item.quantity, Decimal::from(15));
        assert_eq!(updated_item.unit_price, Decimal::from(60));
        assert_eq!(updated_item.total_price, Decimal::from(900));
        assert_eq!(updated_item.notes, Some("Updated purchase order item".to_string()));

        // 6. Test updating with None values (should preserve existing values)
        model.purchase_order_id = 3;
        model.asset_id = None; // This should not change the asset_id from previous value
        model.quantity = Decimal::from(20);
        model.notes = Some("Another update".to_string());

        let mut update_active_none = model.clone().into_active_model();
        update_active_none.purchase_order_id = ActiveValue::Set(model.purchase_order_id);
        update_active_none.asset_id = ActiveValue::NotSet; // This should not update the asset_id
        update_active_none.quantity = ActiveValue::Set(model.quantity);
        update_active_none.notes = ActiveValue::Set(model.notes);

        let updated_none = purchase_order_items_service::update_purchase_order_item(db, item.id, &update_active_none)
            .await
            .expect("Failed to update with None values");
        assert!(updated_none.is_some());
        let updated_none_item = updated_none.unwrap();
        assert_eq!(updated_none_item.purchase_order_id, 3);
        // asset_id should remain as 5 (not None) since we used ActiveValue::NotSet
        assert_eq!(updated_none_item.asset_id, Some(5));
        assert_eq!(updated_none_item.quantity, Decimal::from(20));
        assert_eq!(updated_none_item.notes, Some("Another update".to_string()));

        // 7. Test edge case: update with empty strings
        model.notes = Some("".to_string());
        let mut update_active_empty = model.clone().into_active_model();
        update_active_empty.notes = ActiveValue::Set(model.notes);

        let updated_empty = purchase_order_items_service::update_purchase_order_item(db, item.id, &update_active_empty)
            .await
            .expect("Failed to update with empty strings");
        assert!(updated_empty.is_some());
        let updated_empty_item = updated_empty.unwrap();
        assert_eq!(updated_empty_item.notes, Some("".to_string()));

        // 8. Test update on non-existent ID returns Ok(None)
        let missing_update = purchase_order_items_service::update_purchase_order_item(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // 9. Delete the purchase order item
        let deleted = purchase_order_items_service::delete_purchase_order_item(db, item.id)
            .await
            .expect("Failed to delete purchase order item");
        assert!(deleted);
    }
}
