//! Module for setting up a test database pool for integration tests in the backend.
//!
//! Provides two rstest fixtures:
//! - `db_container`: spins up a shared Postgres container + runs migrations (once)
//! - `test_txn`   : wraps each test in a transaction that rolls back on drop

use rstest::fixture;
use std::sync::OnceLock;
use migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection, DatabaseTransaction, TransactionTrait};
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{runners::AsyncRunner, ContainerAsync},
};

static TEST_CONTAINER: OnceLock<TestContainer> = OnceLock::new();

struct TestContainer {
    db: DatabaseConnection,
    // Keep the container alive for the entire test session.
    _container: ContainerAsync<Postgres>,
}

/// Guard that rolls back the transaction when dropped at the end of each test.
pub struct TxnGuard {
    pub tx: Option<DatabaseTransaction>,
}

impl Drop for TxnGuard {
    fn drop(&mut self) {
        if let Some(tx) = self.tx.take() {
            tokio::spawn(async move {
                let _ = tx.rollback().await;
                log::debug!("Rolled back transaction for test");
            });
        }
    }
}

/// Shared fixture: creates a Postgres container once and runs migrations.
/// Returns the static DatabaseConnection (lifetime lives for the whole process).
#[fixture]
pub async fn db_container() -> &'static DatabaseConnection {
    let container = if let Some(c) = TEST_CONTAINER.get() {
        c
    } else {
        // Spin up a fresh Postgres Docker container
        let container = Postgres::default()
            .with_user("postgres")
            .with_password("postgres")
            .start()
            .await
            .expect("Failed to start Postgres container");

        let host = container.get_host().await.expect("Failed to get host");
        let port = container.get_host_port_ipv4(5432).await.expect("Failed to get port");
        let url = format!("postgres://postgres:postgres@{}:{}/postgres", host, port);

        let db = Database::connect(&url)
            .await
            .expect("Failed to connect to Postgres container");

        Migrator::up(&db, None)
            .await
            .expect("Failed to run migrations");

        let _ = TEST_CONTAINER.set(TestContainer {
            db,
            _container: container,
        });
        TEST_CONTAINER
            .get()
            .expect("Test container was not initialized")
    };

    &container.db
}

/// Per-test fixture: wraps the test in a transaction that rolls back after the test.
/// Use this fixture in every test to ensure data isolation between tests.
#[fixture]
pub async fn test_txn(#[future] db_container: &'static DatabaseConnection) -> TxnGuard {
    let db = db_container.await;
    let tx = db.begin().await.expect("Failed to begin transaction");
    TxnGuard { tx: Some(tx) }
}
