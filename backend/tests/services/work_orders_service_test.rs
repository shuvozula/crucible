//! Integration tests for work_orders_service module
//!
//! This module contains comprehensive integration tests for the work orders service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod work_orders_service_tests {
    use super::*;
    use crucible_backend::services::work_orders_service;
    use crucible_backend::models::{CreateWorkOrder, UpdateWorkOrder, work_orders::{ActiveModel, Entity as WorkOrder}};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_orders(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all work orders
        let result = work_orders_service::get_all_work_orders(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_order_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = work_orders_service::get_work_order_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_work_order(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test work order using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            work_order_number: sea_orm::ActiveValue::Set("WO-TEST-001".to_string()),
            work_instruction_id: sea_orm::ActiveValue::Set(None),
            work_center_id: sea_orm::ActiveValue::Set(None),
            product_id: sea_orm::ActiveValue::Set(None),
            asset_id: sea_orm::ActiveValue::Set(None),
            quantity: sea_orm::ActiveValue::Set(dec!(100)),
            priority: sea_orm::ActiveValue::Set("medium".to_string()),
            status: sea_orm::ActiveValue::Set("pending".to_string()),
            planned_start_date: sea_orm::ActiveValue::Set(None),
            planned_end_date: sea_orm::ActiveValue::Set(None),
            actual_start_date: sea_orm::ActiveValue::Set(None),
            actual_end_date: sea_orm::ActiveValue::Set(None),
            assigned_to: sea_orm::ActiveValue::Set(None),
            notes: sea_orm::ActiveValue::Set(Some("Test work order".to_string())),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the work order
        let created = work_orders_service::create_work_order(&pool, &create_data).await;
        assert!(created.is_ok());

        let work_order = created.unwrap();

        // Verify the created work order has expected values
        assert_eq!(work_order.work_order_number, "WO-TEST-001");
        assert_eq!(work_order.status, "pending");

        // Test retrieving by ID
        let retrieved = work_orders_service::get_work_order_by_id(&pool, work_order.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the work order
        create_data.work_order_number = sea_orm::ActiveValue::Set("WO-TEST-002".to_string());
        create_data.quantity = sea_orm::ActiveValue::Set(dec!(150));
        create_data.status = sea_orm::ActiveValue::Set("completed".to_string());

        let updated = work_orders_service::update_work_order(&pool, work_order.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the work order
        let deleted = work_orders_service::delete_work_order(&pool, work_order.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
