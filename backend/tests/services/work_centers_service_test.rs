//! Integration tests for work_centers_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;

#[cfg(test)]
mod work_centers_service_tests {
    use super::*;
    use crucible_backend::models::work_centers::ActiveModel;
    use crucible_backend::services::work_centers_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_centers(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let result = work_centers_service::get_all_work_centers(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_center_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let result = work_centers_service::get_work_center_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_center(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let mut wc_data = ActiveModel {
            id: ActiveValue::Set(1),
            code: ActiveValue::Set("WC-001".to_string()),
            name: ActiveValue::Set("Test Work Center".to_string()),
            description: ActiveValue::Set(Some("This is a test work center".to_string())),
            location: ActiveValue::Set(Some("Floor 1".to_string())),
            capacity: ActiveValue::Set(Some(100)),
            is_active: ActiveValue::Set(true),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = work_centers_service::create_work_center(db, &wc_data).await;
        assert!(created.is_ok());
        let wc = created.unwrap();
        assert_eq!(wc.name, "Test Work Center");
        assert!(wc.is_active);

        let retrieved = work_centers_service::get_work_center_by_id(db, wc.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        wc_data.name = ActiveValue::Set("Updated Work Center".to_string());
        wc_data.is_active = ActiveValue::Set(false);

        let updated = work_centers_service::update_work_center(db, wc.id, &wc_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        let deleted = work_centers_service::delete_work_center(db, wc.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
