//! Integration tests for production_runs_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;
use rust_decimal::Decimal;

#[cfg(test)]
mod production_runs_service_tests {
    use super::*;
    use crucible_backend::models::{
        manufacturing_orders, production_runs, users, work_centers,
    };
    use crucible_backend::services::production_runs_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_production_runs(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = production_runs_service::get_all_production_runs(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_production_run_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = production_runs_service::get_production_run_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_production_run(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `production_runs::Model`
        let now = Utc::now().naive_utc();
        let mut model = production_runs::Model {
            id: 1,
            manufacturing_order_id: None,
            work_center_id: None,
            operator_id: None,
            start_time: None,
            end_time: None,
            actual_quantity: Some(Decimal::from(100)),
            status: "completed".to_string(),
            notes: Some("Test production run".to_string()),
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let run = production_runs_service::create_production_run(db, &active_model)
            .await
            .expect("Failed to create production run");
        assert_eq!(run.status, "completed");
        assert_eq!(run.actual_quantity, Some(Decimal::from(100)));

        // 3. Exercise all 3 `Related` implementations in `models/production_runs.rs`
        assert!(run.find_related(manufacturing_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(run.find_related(work_centers::Entity).all(db).await.unwrap().is_empty());
        assert!(run.find_related(users::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = production_runs_service::get_production_run_by_id(db, run.id)
            .await
            .expect("Failed to retrieve production run");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = run.id;
        model.status = "in_progress".to_string();
        model.actual_quantity = Some(Decimal::from(150));

        let mut update_active = model.clone().into_active_model();
        update_active.status = ActiveValue::Set(model.status);
        update_active.actual_quantity = ActiveValue::Set(model.actual_quantity);

        let updated = production_runs_service::update_production_run(db, run.id, &update_active)
            .await
            .expect("Failed to update production run");
        assert!(updated.is_some());
        let updated_run = updated.unwrap();
        assert_eq!(updated_run.status, "in_progress");
        assert_eq!(updated_run.actual_quantity, Some(Decimal::from(150)));

        // 6. Delete the production run
        let deleted = production_runs_service::delete_production_run(db, run.id)
            .await
            .expect("Failed to delete production run");
        assert!(deleted);
    }
}
