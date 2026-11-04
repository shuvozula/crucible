//! Integration tests for manufacturing_orders_service module
//!
//! This module contains comprehensive integration tests for the manufacturing orders service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod manufacturing_orders_service_tests {
    use super::*;
    use crucible_backend::services::manufacturing_orders_service;
    use crucible_backend::models::{CreateManufacturingOrder, UpdateManufacturingOrder, manufacturing_orders::{ActiveModel, Entity as ManufacturingOrder}};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_manufacturing_orders(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all manufacturing orders
        let result = manufacturing_orders_service::get_all_manufacturing_orders(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_manufacturing_order_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = manufacturing_orders_service::get_manufacturing_order_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_manufacturing_order(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test manufacturing order using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            mo_number: sea_orm::ActiveValue::Set("MO-TEST-001".to_string()),
            work_order_id: sea_orm::ActiveValue::Set(None),
            asset_id: sea_orm::ActiveValue::Set(None),
            quantity: sea_orm::ActiveValue::Set(dec!(100)),
            status: sea_orm::ActiveValue::Set("pending".to_string()),
            planned_start_date: sea_orm::ActiveValue::Set(None),
            planned_end_date: sea_orm::ActiveValue::Set(None),
            actual_start_date: sea_orm::ActiveValue::Set(None),
            actual_end_date: sea_orm::ActiveValue::Set(None),
            work_center_id: sea_orm::ActiveValue::Set(None),
            assigned_to: sea_orm::ActiveValue::Set(None),
            notes: sea_orm::ActiveValue::Set(Some("Test manufacturing order".to_string())),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the manufacturing order
        let created = manufacturing_orders_service::create_manufacturing_order(&pool, &create_data).await;
        assert!(created.is_ok());

        let manufacturing_order = created.unwrap();

        // Verify the created manufacturing order has expected values
        assert_eq!(manufacturing_order.mo_number, "MO-TEST-001");
        assert_eq!(manufacturing_order.status, "pending");

        // Test retrieving by ID
        let retrieved = manufacturing_orders_service::get_manufacturing_order_by_id(&pool, manufacturing_order.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the manufacturing order
        create_data.mo_number = sea_orm::ActiveValue::Set("MO-TEST-002".to_string());
        create_data.quantity = sea_orm::ActiveValue::Set(dec!(150));
        create_data.status = sea_orm::ActiveValue::Set("completed".to_string());

        let updated = manufacturing_orders_service::update_manufacturing_order(&pool, manufacturing_order.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the manufacturing order
        let deleted = manufacturing_orders_service::delete_manufacturing_order(&pool, manufacturing_order.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
