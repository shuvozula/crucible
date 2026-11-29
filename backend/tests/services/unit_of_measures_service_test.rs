//! Integration tests for unit_of_measures_service module
//!
//! Tests read operations against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod unit_of_measures_service_tests {
    use super::*;
    use crucible_backend::services::unit_of_measures_service;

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
}
