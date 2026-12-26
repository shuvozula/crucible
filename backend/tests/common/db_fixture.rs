//! Module for setting up a test database pool for integration tests in the backend.
//!
//! Provides two rstest fixtures:
//! - `db_container`: spins up a shared Postgres container + runs migrations (once)
//! - `test_txn`   : wraps each test in a transaction that rolls back on drop

use rstest::fixture;
use crucible_backend::migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};
use std::env;
use testcontainers_modules::testcontainers::{
    core::{IntoContainerPort, WaitFor},
    runners::AsyncRunner,
    ContainerAsync, GenericImage, ImageExt,
};


/// Owns the SeaORM connection and the PostGIS container for a single test.
/// When this struct is dropped at the end of the test, `ContainerAsync`
/// automatically stops and removes the Docker container.
pub struct TestDb {
    pub db: DatabaseConnection,
    _container: ContainerAsync<GenericImage>,
}

/**
Per-test fixture: starts a fresh PostGIS container, runs migrations,
and returns a `TestDb` guard that cleans up the container on drop.
*/
#[fixture]
pub async fn test_db() -> TestDb {
    // postgis/postgis, not bare postgres: m028 runs CREATE EXTENSION postgis
    // and work_centers.polygon is geometry(Polygon, 0) (round 4, 2026-12-18).
    let container: ContainerAsync<GenericImage> = GenericImage::new("postgis/postgis", "16-3.5")
        .with_exposed_port(5432.tcp())
        .with_wait_for(WaitFor::message_on_stderr(
            "database system is ready to accept connections",
        ))
        .with_env_var("POSTGRES_USER", "postgres")
        .with_env_var("POSTGRES_PASSWORD", "postgres")
        // testcontainers' default 60s startup budget flakes when ~18 parallel
        // tests cold-boot PostGIS at once; 180s keeps contention from failing start().
        .with_startup_timeout(std::time::Duration::from_secs(180))
        .start()
        .await
        .expect("Failed to start PostGIS container");

    let host = container.get_host().await.expect("Failed to get host");
    let port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("Failed to get port");
    let url = format!("postgres://postgres:postgres@{}:{}/postgres", host, port);

    let db = Database::connect(&url)
        .await
        .expect("Failed to connect to Postgres container");

    // Export the container URL so `resolve_database_url()` (used by seed migrations)
    // connects to this container, not the default k8s host.
    env::set_var("DATABASE_URL", url);

    Migrator::up(&db, None)
        .await
        .expect("Failed to run migrations");

    TestDb {
        db,
        _container: container,
    }
}
