//! Integration tests for mboms_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;

#[cfg(test)]
mod mboms_service_tests {
    use super::*;
    use crucible_backend::models::mboms::ActiveModel;
    use crucible_backend::services::mboms_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_mboms(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let result = mboms_service::get_all_mboms(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_mbom_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let result = mboms_service::get_mbom_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_mbom(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let mut mbom_data = ActiveModel {
            id: ActiveValue::Set(1),
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(None),
            version: ActiveValue::Set("1.0".to_string()),
            description: ActiveValue::Set(Some("Test MBOM".to_string())),
            effective_date: ActiveValue::Set(None),
            status: ActiveValue::Set("active".to_string()),
            created_by: ActiveValue::Set(None),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = mboms_service::create_mbom(db, &mbom_data).await;
        assert!(created.is_ok());
        let mbom = created.unwrap();

        assert_eq!(mbom.version, "1.0");
        assert_eq!(mbom.status, "active");

        // Retrieve by ID
        let retrieved = mboms_service::get_mbom_by_id(db, mbom.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Update
        mbom_data.version = ActiveValue::Set("2.0".to_string());
        mbom_data.status = ActiveValue::Set("inactive".to_string());

        let updated = mboms_service::update_mbom(db, mbom.id, &mbom_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Delete
        let deleted = mboms_service::delete_mbom(db, mbom.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
