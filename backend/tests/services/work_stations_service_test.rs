//! Integration tests for the work_stations_service module.
//!
//! `test_db` boots a fresh migrated Postgres per test — data migrations
//! included — so the seeded work centers / assets are available as fixtures.
//! Assertions are folded into few fat tests because each one pays a full
//! container boot plus the whole migration chain.

use rstest::*;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod work_stations_service_tests {
    use super::*;
    use chrono::Utc;
    use crucible_backend::models::{work_station_assets, work_stations};
    use crucible_backend::services::{assets_service, work_centers_service, work_stations_service};
    use sea_orm::{ActiveValue, IntoActiveModel};

    /// The first seeded work center — stations hang off a center, and the seed
    /// plants five, so one always exists.
    async fn seeded_work_center_id(db: &sea_orm::DatabaseConnection) -> i32 {
        work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch work centers")
            .first()
            .expect("a seeded work center")
            .id
    }

    fn station_active_model(work_center_id: i32, code: &str, name: &str) -> work_stations::ActiveModel {
        let now = Utc::now().naive_utc();
        work_stations::ActiveModel {
            id: ActiveValue::NotSet,
            work_center_id: ActiveValue::Set(work_center_id),
            code: ActiveValue::Set(code.to_string()),
            name: ActiveValue::Set(name.to_string()),
            description: ActiveValue::NotSet,
            kind: ActiveValue::Set("bench".to_string()),
            // shape is `#[sea_orm(ignore)]` — NULL until an API call stores one.
            is_active: ActiveValue::Set(true),
            is_cabinet: ActiveValue::Set(false),
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        }
    }

    #[rstest]
    #[tokio::test]
    async fn test_work_station_crud(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let wc_id = seeded_work_center_id(db).await;

        // Create
        let station = work_stations_service::create_work_station(db, &station_active_model(wc_id, "WS-SVC-CRUD-01", "CRUD Station"))
            .await
            .expect("create work station");
        assert_eq!(station.code, "WS-SVC-CRUD-01");
        assert_eq!(station.work_center_id, wc_id);

        // Read by id
        let fetched = work_stations_service::get_work_station_by_id(db, station.id)
            .await
            .expect("get by id")
            .expect("station found");
        assert_eq!(fetched.id, station.id);

        // List by center includes it
        let by_center = work_stations_service::get_work_stations_by_center(db, wc_id)
            .await
            .expect("list by center");
        assert!(by_center.iter().any(|s| s.id == station.id));

        // Update
        let mut active = fetched.clone().into_active_model();
        active.name = ActiveValue::Set("Renamed Station".to_string());
        let updated = work_stations_service::update_work_station(db, &active)
            .await
            .expect("update work station");
        assert_eq!(updated.name, "Renamed Station");

        // Delete
        let deleted = work_stations_service::delete_work_station(db, station.id)
            .await
            .expect("delete work station");
        assert!(deleted);
        let gone = work_stations_service::get_work_station_by_id(db, station.id)
            .await
            .expect("get after delete");
        assert!(gone.is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_find_work_station_by_code(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let wc_id = seeded_work_center_id(db).await;

        let station = work_stations_service::create_work_station(db, &station_active_model(wc_id, "WS-SVC-CODE-01", "Code Lookup"))
            .await
            .expect("create work station");
        let found = work_stations_service::find_work_station_by_code(db, "WS-SVC-CODE-01")
            .await
            .expect("find by code")
            .expect("found by code");
        assert_eq!(found.id, station.id);

        let missing = work_stations_service::find_work_station_by_code(db, "WS-NOPE-99")
            .await
            .expect("find missing");
        assert!(missing.is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_assign_and_unassign_equipment(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let wc_id = seeded_work_center_id(db).await;
        let asset_id = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets")
            .first()
            .expect("a seeded asset")
            .id;

        let station = work_stations_service::create_work_station(db, &station_active_model(wc_id, "WS-SVC-ASSIGN-01", "Assign Station"))
            .await
            .expect("create work station");

        // Assign
        let now = Utc::now().naive_utc();
        let assignment = work_stations_service::assign_asset_to_station(
            db,
            &work_station_assets::ActiveModel {
                id: ActiveValue::NotSet,
                work_station_id: ActiveValue::Set(station.id),
                asset_id: ActiveValue::Set(asset_id),
                pos_x: ActiveValue::Set(None),
                pos_y: ActiveValue::Set(None),
                created_at: ActiveValue::Set(now),
                updated_at: ActiveValue::Set(now),
            },
        )
        .await
        .expect("assign equipment");
        assert_eq!(assignment.asset_id, asset_id);

        // The duplicate-pair lookup finds it
        let found = work_stations_service::find_station_asset(db, station.id, asset_id)
            .await
            .expect("find assignment")
            .expect("assignment found");
        assert_eq!(found.id, assignment.id);

        // Unassign
        let deleted = work_stations_service::unassign_asset_from_station(db, assignment.id)
            .await
            .expect("unassign");
        assert!(deleted);
        let still = work_stations_service::find_station_asset(db, station.id, asset_id)
            .await
            .expect("find after unassign");
        assert!(still.is_none());
    }
}