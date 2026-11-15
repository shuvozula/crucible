//! Integration tests for manufacturing_orders_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::{test_db, TestDb};
use rust_decimal::Decimal;

#[cfg(test)]
mod manufacturing_orders_service_tests {
    use super::*;
    use crucible_backend::models::manufacturing_orders::ActiveModel;
    use crucible_backend::services::manufacturing_orders_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_manufacturing_orders(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = manufacturing_orders_service::get_all_manufacturing_orders(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_manufacturing_order_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = manufacturing_orders_service::get_manufacturing_order_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_manufacturing_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let mut mo_data = ActiveModel {
            id: ActiveValue::Set(1),
            mo_number: ActiveValue::Set("MO-001".to_string()),
            work_order_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(None),
            asset_id: ActiveValue::Set(None),
            quantity: ActiveValue::Set(Decimal::from(100)),
            status: ActiveValue::Set("pending".to_string()),
            planned_start_date: ActiveValue::Set(None),
            planned_end_date: ActiveValue::Set(None),
            actual_start_date: ActiveValue::Set(None),
            actual_end_date: ActiveValue::Set(None),
            work_center_id: ActiveValue::Set(None),
            assigned_to: ActiveValue::Set(None),
            notes: ActiveValue::Set(Some("Test manufacturing order".to_string())),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = manufacturing_orders_service::create_manufacturing_order(db, &mo_data).await;
        assert!(created.is_ok());
        let mo = created.unwrap();
        assert_eq!(mo.mo_number, "MO-001");
        assert_eq!(mo.status, "pending");

        let retrieved = manufacturing_orders_service::get_manufacturing_order_by_id(db, mo.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        mo_data.mo_number = ActiveValue::Set("MO-002".to_string());
        mo_data.status = ActiveValue::Set("completed".to_string());
        mo_data.quantity = ActiveValue::Set(Decimal::from(150));

        let updated = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &mo_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        let deleted = manufacturing_orders_service::delete_manufacturing_order(db, mo.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
