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
    use chrono::SubsecRound;
use crucible_backend::models::{
        manufacturing_orders, production_runs, production_runs::ProductionRunStatus, users, work_centers,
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
            status: ProductionRunStatus::Completed,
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
        assert_eq!(run.status, ProductionRunStatus::Completed);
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
        model.status = ProductionRunStatus::InProgress;
        model.actual_quantity = Some(Decimal::from(150));

        let mut update_active = model.clone().into_active_model();
        update_active.status = ActiveValue::Set(model.status);
        update_active.actual_quantity = ActiveValue::Set(model.actual_quantity);

        let updated = production_runs_service::update_production_run(db, run.id, &update_active)
            .await
            .expect("Failed to update production run");
        assert!(updated.is_some());
        let updated_run = updated.unwrap();
        assert_eq!(updated_run.status, ProductionRunStatus::InProgress);
        assert_eq!(updated_run.actual_quantity, Some(Decimal::from(150)));

        // 6. Delete the production run
        let deleted = production_runs_service::delete_production_run(db, run.id)
            .await
            .expect("Failed to delete production run");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_comprehensive_boundary_conditions_production_run(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a base production run
        let now = Utc::now().naive_utc().trunc_subsecs(6);
        let model = production_runs::Model {
            id: 1,
            manufacturing_order_id: None,
            work_center_id: None,
            operator_id: None,
            start_time: None,
            end_time: None,
            actual_quantity: Some(Decimal::from(100)),
            status: ProductionRunStatus::Completed,
            notes: Some("Test boundary conditions".to_string()),
            created_at: now,
            updated_at: now,
        };

        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let run = production_runs_service::create_production_run(db, &active_model)
            .await
            .expect("Failed to create production run");

        // Test 1: Update with all fields set to NotSet (should preserve existing values)
        let mut no_update_model = model.clone().into_active_model();
        no_update_model.manufacturing_order_id = ActiveValue::NotSet;
        no_update_model.work_center_id = ActiveValue::NotSet;
        no_update_model.operator_id = ActiveValue::NotSet;
        no_update_model.start_time = ActiveValue::NotSet;
        no_update_model.end_time = ActiveValue::NotSet;
        no_update_model.actual_quantity = ActiveValue::NotSet;
        no_update_model.status = ActiveValue::NotSet;
        no_update_model.notes = ActiveValue::NotSet;

        let updated_no = production_runs_service::update_production_run(db, run.id, &no_update_model)
            .await
            .expect("Failed to update with no changes");
        assert!(updated_no.is_some());
        let updated_no_run = updated_no.unwrap();
        // All fields should remain unchanged
        assert_eq!(updated_no_run.manufacturing_order_id, None);
        assert_eq!(updated_no_run.work_center_id, None);
        assert_eq!(updated_no_run.operator_id, None);
        assert_eq!(updated_no_run.actual_quantity, Some(Decimal::from(100)));
        assert_eq!(updated_no_run.status, ProductionRunStatus::Completed);
        assert_eq!(updated_no_run.notes, Some("Test boundary conditions".to_string()));

        // Test 2: Update with only some fields set to NotSet
        let mut partial_update_model = model.clone().into_active_model();
        partial_update_model.manufacturing_order_id = ActiveValue::Set(Some(1)); // Should update to 1
        partial_update_model.work_center_id = ActiveValue::NotSet; // Should remain unchanged (None)
        partial_update_model.operator_id = ActiveValue::Set(Some(2)); // Should update to 2
        partial_update_model.start_time = ActiveValue::Set(Some(now)); // Should update to now
        partial_update_model.end_time = ActiveValue::NotSet; // Should remain unchanged (None)
        partial_update_model.actual_quantity = ActiveValue::Set(Some(Decimal::from(200))); // Should update to 200
        partial_update_model.status = ActiveValue::Set(ProductionRunStatus::InProgress); // Should update to "in_progress"
        partial_update_model.notes = ActiveValue::Set(Some("Partial update test".to_string())); // Should update

        let updated_partial = production_runs_service::update_production_run(db, run.id, &partial_update_model)
            .await
            .expect("Failed to update with partial changes");
        assert!(updated_partial.is_some());
        let updated_partial_run = updated_partial.unwrap();
        assert_eq!(updated_partial_run.manufacturing_order_id, Some(1));
        assert_eq!(updated_partial_run.work_center_id, None); // Should remain unchanged
        assert_eq!(updated_partial_run.operator_id, Some(2));
        assert_eq!(updated_partial_run.start_time, Some(now));
        assert_eq!(updated_partial_run.end_time, None); // Should remain unchanged
        assert_eq!(updated_partial_run.actual_quantity, Some(Decimal::from(200)));
        assert_eq!(updated_partial_run.status, ProductionRunStatus::InProgress);
        assert_eq!(updated_partial_run.notes, Some("Partial update test".to_string()));

        // Test 3: Update with all fields set to valid values
        let mut full_update_model = model.clone().into_active_model();
        full_update_model.manufacturing_order_id = ActiveValue::Set(Some(3));
        full_update_model.work_center_id = ActiveValue::Set(Some(4));
        full_update_model.operator_id = ActiveValue::Set(Some(5));
        full_update_model.start_time = ActiveValue::Set(Some(now));
        full_update_model.end_time = ActiveValue::Set(Some(now));
        full_update_model.actual_quantity = ActiveValue::Set(Some(Decimal::from(300)));
        full_update_model.status = ActiveValue::Set(ProductionRunStatus::Completed);
        full_update_model.notes = ActiveValue::Set(Some("Full update test".to_string()));

        let updated_full = production_runs_service::update_production_run(db, run.id, &full_update_model)
            .await
            .expect("Failed to update with full changes");
        assert!(updated_full.is_some());
        let updated_full_run = updated_full.unwrap();
        assert_eq!(updated_full_run.manufacturing_order_id, Some(3));
        assert_eq!(updated_full_run.work_center_id, Some(4));
        assert_eq!(updated_full_run.operator_id, Some(5));
        assert_eq!(updated_full_run.start_time, Some(now));
        assert_eq!(updated_full_run.end_time, Some(now));
        assert_eq!(updated_full_run.actual_quantity, Some(Decimal::from(300)));
        assert_eq!(updated_full_run.status, ProductionRunStatus::Completed);
        assert_eq!(updated_full_run.notes, Some("Full update test".to_string()));

        // Test 4: Update with specific fields set to None
        let mut none_update_model = model.clone().into_active_model();
        none_update_model.manufacturing_order_id = ActiveValue::Set(None); // Should update to None
        none_update_model.work_center_id = ActiveValue::Set(None); // Should update to None
        none_update_model.operator_id = ActiveValue::Set(None); // Should update to None

        let updated_none = production_runs_service::update_production_run(db, run.id, &none_update_model)
            .await
            .expect("Failed to update with None values");
        assert!(updated_none.is_some());
        let updated_none_run = updated_none.unwrap();
        assert_eq!(updated_none_run.manufacturing_order_id, None);
        assert_eq!(updated_none_run.work_center_id, None);
        assert_eq!(updated_none_run.operator_id, None);

        // Clean up
        let deleted = production_runs_service::delete_production_run(db, run.id)
            .await
            .expect("Failed to delete production run");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_update_nonexistent_production_run(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Try to update a production run that doesn't exist
        let model = production_runs::Model {
            id: 999999, // Non-existent ID
            manufacturing_order_id: None,
            work_center_id: None,
            operator_id: None,
            start_time: None,
            end_time: None,
            actual_quantity: Some(Decimal::from(100)),
            status: ProductionRunStatus::Completed,
            notes: Some("Test nonexistent run".to_string()),
            created_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
        };

        let active_model = model.clone().into_active_model();

        // This should return Ok(None) for a non-existent ID, not an error
        let result = production_runs_service::update_production_run(db, 999999, &active_model)
            .await
            .expect("Failed to update nonexistent production run");

        assert!(result.is_none());
    }
}
