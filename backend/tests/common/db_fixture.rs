//! Module for setting up a test database pool for integration tests in the backend

use rstest::fixture;
use std::sync::OnceLock;
use migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection, DatabaseTransaction, TransactionTrait};
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{runners::AsyncRunner, ContainerAsync},
};
use uuid::Uuid;

// Import all models for table creation
use crucible_backend::models::*;

static TEST_SESSION: OnceLock<TestSession> = OnceLock::new();

pub struct TestSession {
    pub db: DatabaseConnection,
    // We keep this here so the container stays alive for the entire test session.
    _container: ContainerAsync<Postgres>,
}

pub struct TxnGaurd {
    pub tx: DatabaseTransaction,
}

impl Drop for TxnGaurd {
    fn drop(&mut self) {
        // Rollback the transaction when the guard is dropped
        let _ = self.tx.rollback();
        log::debug!("Rolled back transaction for test");
    }
}

/**
Create a test database pool with isolated database and initialized tables
Executes instantly for every test because it pulls  from a statically
initialized OnceLock under the hood.
*/
#[fixture]
pub async fn db_pool() -> &'static DatabaseConnection {
    let session = if let Some(c) = TEST_SESSION.get() {
        c
    } else {
        // Spin up a fresh Postgres Docker container
        let container = Postgres::default()
            .with_user("postgres")
            .with_password("postgres")
            .start()
            .await
            .expect("Failed to start Postgres container");

        // Fetch the dynamic port Docker assigned to this container
        let host = container.get_host().await.expect("Failed to get host");;
        let port = container.get_host_port_ipv4(5432).await.expect("Failed to get host port");
        let base_url = format!("postgres://postgres:postgres@{}:{}/postgres", host, port);

        // establish SeaORM connection pool
        let db = Database::connect(&base_url)
            .await
            .expect("Failed to connect to Postgres container");

        // setup tables / run migrations
        Migrator::up(&db, None)
            .await
            .expect("Failed to run migrations");

        // store it globally to reuse in tests
        TEST_SESSION.get_or_init(|| TestSession {
            db,
            _container: container,
        })
    };

    &session.db
}


#[fixture]
pub async fn txn(#[future] db_pool: &'static DatabaseConnection) -> TxnGaurd {
    let db = db_pool.await;
    let txn = db.begin_partial_transaction()
        .await
        .expect("Failed to begin transaction");

    TxnGaurd { txn }
}
