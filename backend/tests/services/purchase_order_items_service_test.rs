//! Integration tests for purchase_order_items_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use rstest::*;
use rust_decimal::Decimal;

#[cfg(test)]
mod purchase_order_items_service_tests {
    use super::*;
    use crucible_backend::models::{
        assets, products, purchase_order_items, purchase_orders,
    };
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
            asset_id: None,
            product_id: None,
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
        assert_eq!(item.unit_price, Decimal::from(50));
        assert_eq!(item.total_price, Decimal::from(500));

        // 3. Exercise all 3 `Related` implementations in `models/purchase_order_items.rs`
        assert!(item.find_related(purchase_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(item.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(item.find_related(products::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = purchase_order_items_service::get_purchase_order_item_by_id(db, item.id)
            .await
            .expect("Failed to retrieve purchase order item");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = item.id;
        model.quantity = Decimal::from(15);
        model.unit_price = Decimal::from(60);
        model.total_price = Decimal::from(900);

        let mut update_active = model.clone().into_active_model();
        update_active.quantity = ActiveValue::Set(model.quantity);
        update_active.unit_price = ActiveValue::Set(model.unit_price);
        update_active.total_price = ActiveValue::Set(model.total_price);

        let updated = purchase_order_items_service::update_purchase_order_item(db, item.id, &update_active)
            .await
            .expect("Failed to update purchase order item");
        assert!(updated.is_some());
        let updated_item = updated.unwrap();
        assert_eq!(updated_item.quantity, Decimal::from(15));
        assert_eq!(updated_item.unit_price, Decimal::from(60));
        assert_eq!(updated_item.total_price, Decimal::from(900));

        // 6. Delete the purchase order item
        let deleted = purchase_order_items_service::delete_purchase_order_item(db, item.id)
            .await
            .expect("Failed to delete purchase order item");
        assert!(deleted);
    }
}
