//! Integration tests for production_runs_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;
use rust_decimal::Decimal;

#[cfg(test)]
mod production_runs_service_tests {
    use super::*;
    use crucible_backend::models::production_runs::ActiveModel;
    use crucible_backend::services::production_runs_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_production_runs(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;
        let result = production_runs_service::get_all_production_runs(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_production_run_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;
        let result = production_runs_service::get_production_run_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_production_run(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;
        let mut run_data = ActiveModel {
            id: ActiveValue::Set(1),
            manufacturing_order_id: ActiveValue::Set(None),
            work_center_id: ActiveValue::Set(None),
            operator_id: ActiveValue::Set(None),
            start_time: ActiveValue::Set(None),
            end_time: ActiveValue::Set(None),
            actual_quantity: ActiveValue::Set(Some(Decimal::from(100))),
            status: ActiveValue::Set("completed".to_string()),
            notes: ActiveValue::Set(Some("Test production run".to_string())),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = production_runs_service::create_production_run(db, &run_data).await;
        assert!(created.is_ok());
        let run = created.unwrap();
        assert_eq!(run.status, "completed");

        let retrieved = production_runs_service::get_production_run_by_id(db, run.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        run_data.status = ActiveValue::Set("in_progress".to_string());
        run_data.actual_quantity = ActiveValue::Set(Some(Decimal::from(150)));

        let updated = production_runs_service::update_production_run(db, run.id, &run_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        let deleted = production_runs_service::delete_production_run(db, run.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
