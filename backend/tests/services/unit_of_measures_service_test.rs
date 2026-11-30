//! Integration tests for unit_of_measures_service module
//!
//! Tests read and write operations against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod unit_of_measures_service_tests {
    use super::*;
    use crucible_backend::models::unit_of_measures;
    use crucible_backend::services::unit_of_measures_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_uoms(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = unit_of_measures_service::get_all_uoms(db).await;
        assert!(result.is_ok());
        let uoms = result.unwrap();
        // Verify all 15 seed UOMs are present.
        assert_eq!(uoms.len(), 15);
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_uom_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Fetch a known seed UOM (ID 1 = "EA").
        let result = unit_of_measures_service::get_uom_by_id(db, 1).await;
        assert!(result.is_ok());
        let uom = result.unwrap().expect("Seed UOM EA should exist");
        assert_eq!(uom.code, "EA");
        assert_eq!(uom.name, "Each");

        // Fetch a non-existent UOM.
        let none_result = unit_of_measures_service::get_uom_by_id(db, 999_999).await;
        assert!(none_result.is_ok());
        assert!(none_result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_uom(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let active_model = unit_of_measures::ActiveModel {
            id: ActiveValue::NotSet,
            code: ActiveValue::Set("TEST_UNIT".to_string()),
            name: ActiveValue::Set("Test Unit".to_string()),
            description: ActiveValue::Set(Some("A test unit of measure".to_string())),
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        };

        let result = unit_of_measures_service::create_uom(db, &active_model).await;
        assert!(result.is_ok());
        let created = result.unwrap();
        assert_eq!(created.code, "TEST_UNIT");
        assert_eq!(created.name, "Test Unit");
        assert_eq!(created.description, Some("A test unit of measure".to_string()));
        assert!(created.id > 0);

        // Verify it appears in get_all_uoms (now 16 seed UOMs + 1 created).
        let all = unit_of_measures_service::get_all_uoms(db).await.unwrap();
        assert_eq!(all.len(), 16);
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_uom_minimal(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let active_model = unit_of_measures::ActiveModel {
            id: ActiveValue::NotSet,
            code: ActiveValue::Set("MINIMAL".to_string()),
            name: ActiveValue::Set("Minimal".to_string()),
            description: ActiveValue::NotSet,
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        };

        let result = unit_of_measures_service::create_uom(db, &active_model).await;
        assert!(result.is_ok());
        let created = result.unwrap();
        assert_eq!(created.code, "MINIMAL");
        assert!(created.description.is_none());
        assert!(created.id > 0);
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_uom_duplicate_code_and_name(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        // Try to create a UOM with the exact same (code, name) pair as seed data ("EA", "Each").
        // The composite unique index on (code, name) should reject this.
        let active_model = unit_of_measures::ActiveModel {
            id: ActiveValue::NotSet,
            code: ActiveValue::Set("EA".to_string()),
            name: ActiveValue::Set("Each".to_string()), // exact duplicate of seed UOM #1
            description: ActiveValue::NotSet,
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        };

        let result = unit_of_measures_service::create_uom(db, &active_model).await;
        // The composite unique constraint on (code, name) should reject the duplicate.
        assert!(result.is_err());
    }
}
