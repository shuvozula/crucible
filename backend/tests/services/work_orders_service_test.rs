//! Integration tests for work_orders_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;
use rust_decimal::Decimal;

#[cfg(test)]
mod work_orders_service_tests {
    use super::*;
    use crucible_backend::models::{
        assets, products, users, work_centers, work_instructions, work_orders,
    };
    use crucible_backend::services::work_orders_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_orders(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = work_orders_service::get_all_work_orders(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_order_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = work_orders_service::get_work_order_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `work_orders::Model`
        let now = Utc::now().naive_utc();
        let mut model = work_orders::Model {
            id: 1,
            work_order_number: "WO-001".to_string(),
            work_instruction_id: None,
            work_center_id: None,
            product_id: None,
            asset_id: None,
            quantity: Decimal::from(100),
            priority: "medium".to_string(),
            status: "pending".to_string(),
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: None,
            notes: Some("Test work order".to_string()),
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let wo = work_orders_service::create_work_order(db, &active_model)
            .await
            .expect("Failed to create work order");
        assert_eq!(wo.work_order_number, "WO-001");
        assert_eq!(wo.status, "pending");
        assert_eq!(wo.quantity, Decimal::from(100));

        // 3. Exercise all 5 `Related` implementations in `models/work_orders.rs`
        assert!(wo.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(wo.find_related(users::Entity).all(db).await.unwrap().is_empty());
        assert!(wo.find_related(work_instructions::Entity).all(db).await.unwrap().is_empty());
        assert!(wo.find_related(work_centers::Entity).all(db).await.unwrap().is_empty());
        assert!(wo.find_related(products::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = work_orders_service::get_work_order_by_id(db, wo.id)
            .await
            .expect("Failed to retrieve work order");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = wo.id;
        model.work_order_number = "WO-002".to_string();
        model.status = "completed".to_string();
        model.quantity = Decimal::from(150);

        let mut update_active = model.clone().into_active_model();
        update_active.work_order_number = ActiveValue::Set(model.work_order_number);
        update_active.status = ActiveValue::Set(model.status);
        update_active.quantity = ActiveValue::Set(model.quantity);

        let updated = work_orders_service::update_work_order(db, wo.id, &update_active)
            .await
            .expect("Failed to update work order");
        assert!(updated.is_some());
        let updated_wo = updated.unwrap();
        assert_eq!(updated_wo.work_order_number, "WO-002");
        assert_eq!(updated_wo.status, "completed");
        assert_eq!(updated_wo.quantity, Decimal::from(150));

        // 6. Delete the work order
        let deleted = work_orders_service::delete_work_order(db, wo.id)
            .await
            .expect("Failed to delete work order");
        assert!(deleted);
    }
}
