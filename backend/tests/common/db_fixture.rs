//! Module for setting up a test database pool for integration tests in the backend.
//!
//! Provides two rstest fixtures:
//! - `db_container`: spins up a shared Postgres container + runs migrations (once)
//! - `test_txn`   : wraps each test in a transaction that rolls back on drop

use rstest::fixture;
use crucible_backend::migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};
use std::env;
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{runners::AsyncRunner, ContainerAsync},
};


/// Owns the SeaORM connection and the Postgres container for a single test.
/// When this struct is dropped at the end of the test, `ContainerAsync`
/// automatically stops and removes the Docker container.
pub struct TestDb {
    pub db: DatabaseConnection,
    _container: ContainerAsync<Postgres>,
}

/**
Per-test fixture: starts a fresh Postgres container, runs migrations,
and returns a `TestDb` guard that cleans up the container on drop.
*/
#[fixture]
pub async fn test_db() -> TestDb {
    let container = Postgres::default()
        .with_user("postgres")
        .with_password("postgres")
        .start()
        .await
        .expect("Failed to start Postgres container");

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
