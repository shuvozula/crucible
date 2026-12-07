//! Integration tests for vendors_service module
//!
//! Covers the CRUD round-trip, focusing on the `website_url` column added by
//! migration m20261206_009_vendor_website_url for the Add-Asset wizard's Buy
//! flow (each vendor card links to its storefront).

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod vendors_service_tests {
    use super::*;
    use crucible_backend::models::vendors;
    use crucible_backend::services::vendors_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_vendor_create_round_trip_with_website_url(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let active = vendors::ActiveModel {
            id: ActiveValue::NotSet,
            vendor_name: ActiveValue::Set("Round Trip Vendor".to_string()),
            description: ActiveValue::Set(Some("website_url round-trip".to_string())),
            approved_vendor: ActiveValue::Set(true),
            website_url: ActiveValue::Set(Some("https://example.com/shop".to_string())),
        };
        let created = vendors_service::create_vendor(db, &active)
            .await
            .expect("insert failed");
        assert_eq!(created.website_url.as_deref(), Some("https://example.com/shop"));

        let fetched = vendors_service::get_vendor_by_id(db, created.id)
            .await
            .expect("fetch failed")
            .expect("vendor missing after insert");
        assert_eq!(fetched.vendor_name, "Round Trip Vendor");
        assert_eq!(fetched.website_url.as_deref(), Some("https://example.com/shop"));

        let all = vendors_service::get_all_vendors(db).await.expect("list failed");
        assert!(all.iter().any(|v| v.id == created.id));
    }

    #[rstest]
    #[tokio::test]
    async fn test_update_vendor_renames_and_preserves_website_url(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let active = vendors::ActiveModel {
            id: ActiveValue::NotSet,
            vendor_name: ActiveValue::Set("Rename Me Vendor".to_string()),
            description: ActiveValue::Set(None),
            approved_vendor: ActiveValue::Set(true),
            website_url: ActiveValue::Set(Some("https://rename.example.com".to_string())),
        };
        let created = vendors_service::create_vendor(db, &active)
            .await
            .expect("insert failed");

        // A caller that doesn't touch website_url passes NotSet, so the
        // update must leave the stored URL alone.
        let update = vendors::ActiveModel {
            id: ActiveValue::Set(created.id),
            vendor_name: ActiveValue::Set("Renamed Vendor".to_string()),
            description: ActiveValue::Set(Some("renamed".to_string())),
            approved_vendor: ActiveValue::Set(true),
            website_url: ActiveValue::NotSet,
        };
        let updated = vendors_service::update_vendor(db, created.id, &update)
            .await
            .expect("update failed")
            .expect("vendor missing");
        assert_eq!(updated.vendor_name, "Renamed Vendor");
        assert_eq!(
            updated.website_url.as_deref(),
            Some("https://rename.example.com")
        );
    }
}