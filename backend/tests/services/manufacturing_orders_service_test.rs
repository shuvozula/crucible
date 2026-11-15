//! Integration tests for manufacturing_orders_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use chrono::Utc;
use crate::common::{test_db, TestDb};
use rust_decimal::Decimal;

#[cfg(test)]
mod manufacturing_orders_service_tests {
    use super::*;
    use crucible_backend::models::{manufacturing_orders, assets, work_orders, products, work_centers, users, production_runs};
    use crucible_backend::services::manufacturing_orders_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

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

        let now = Utc::now().naive_local();
        let mut model = manufacturing_orders::Model {
            id: 1,
            mo_number: "MO-001".to_string(),
            work_order_id: None,
            product_id: None,
            asset_id: None,
            quantity: Decimal::from(100),
            status: "pending".to_string(),
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            work_center_id: None,
            assigned_to: None,
            notes: Some("Test manufacturing order".to_string()),
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let mo = manufacturing_orders_service::create_manufacturing_order(db, &active_model)
            .await
            .expect("Failed to create manufacturing order");
        assert_eq!(mo.mo_number, "MO-001");
        assert_eq!(mo.status, "pending");
        assert_eq!(mo.quantity, Decimal::from(100));

        // 3. Exercise all 6 `Related` implementations in `models/manufacturing_orders.rs`
        assert!(mo.find_related(work_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(products::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(work_centers::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(users::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(production_runs::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = manufacturing_orders_service::get_manufacturing_order_by_id(db, mo.id)
            .await
            .expect("Failed to retrieve manufacturing order");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = mo.id;
        model.mo_number = "MO-002".to_string();
        model.status = "completed".to_string();
        model.quantity = Decimal::from(150);

        let mut update_active = model.clone().into_active_model();
        update_active.mo_number = ActiveValue::Set(model.mo_number);
        update_active.status = ActiveValue::Set(model.status);
        update_active.quantity = ActiveValue::Set(model.quantity);

        let updated = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &update_active)
            .await
            .expect("Failed to update manufacturing order");
        assert!(updated.is_some());
        let updated_mo = updated.unwrap();
        assert_eq!(updated_mo.mo_number, "MO-002");
        assert_eq!(updated_mo.status, "completed");
        assert_eq!(updated_mo.quantity, Decimal::from(150));

        // 6. Delete the manufacturing order
        let deleted = manufacturing_orders_service::delete_manufacturing_order(db, mo.id)
            .await
            .expect("Failed to delete manufacturing order");
        assert!(deleted);
    }
}
