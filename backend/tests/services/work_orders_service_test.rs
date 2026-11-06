//! Integration tests for work_orders_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;
use rust_decimal::Decimal;

#[cfg(test)]
mod work_orders_service_tests {
    use super::*;
    use crucible_backend::models::work_orders::ActiveModel;
    use crucible_backend::services::work_orders_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_orders(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;
        let result = work_orders_service::get_all_work_orders(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_order_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection

    ) {
        let db = db.await;
        let result = work_orders_service::get_work_order_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_order(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection

    ) {
        let db = db.await;
        let mut wo_data = ActiveModel {
            id: ActiveValue::Set(1),
            work_order_number: ActiveValue::Set("WO-001".to_string()),
            work_instruction_id: ActiveValue::Set(None),
            work_center_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(None),
            asset_id: ActiveValue::Set(None),
            quantity: ActiveValue::Set(Decimal::from(100)),
            priority: ActiveValue::Set("medium".to_string()),
            status: ActiveValue::Set("pending".to_string()),
            planned_start_date: ActiveValue::Set(None),
            planned_end_date: ActiveValue::Set(None),
            actual_start_date: ActiveValue::Set(None),
            actual_end_date: ActiveValue::Set(None),
            assigned_to: ActiveValue::Set(None),
            notes: ActiveValue::Set(Some("Test work order".to_string())),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = work_orders_service::create_work_order(db, &wo_data).await;
        assert!(created.is_ok());
        let wo = created.unwrap();
        assert_eq!(wo.work_order_number, "WO-001");
        assert_eq!(wo.status, "pending");

        let retrieved = work_orders_service::get_work_order_by_id(db, wo.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        wo_data.work_order_number = ActiveValue::Set("WO-002".to_string());
        wo_data.status = ActiveValue::Set("completed".to_string());
        wo_data.quantity = ActiveValue::Set(Decimal::from(150));

        let updated = work_orders_service::update_work_order(db, wo.id, &wo_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        let deleted = work_orders_service::delete_work_order(db, wo.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
