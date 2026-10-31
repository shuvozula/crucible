//! Module for setting up a test database pool for integration tests in the backend

use rstest::*;
use std::sync::OnceLock;
use sqlx::{Connection, Executor, PgConnection, PgPool};
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{runners::AsyncRunner, ContainerAsync},
};
use uuid::Uuid;

// Global variable to keep the Docker container alive for the entire test session (Pytest Session Scope)
static POSTGRES_CONTAINER: OnceLock<ContainerAsync<Postgres>> = OnceLock::new();

/// Create a test database pool with isolated database
/// This replicates the Pytest fixture pattern by spinning up a container,
/// creating a unique database, running migrations, and returning a connection pool
#[fixture]
pub async fn db_pool() -> PgPool {
    // 1. Ensure the Docker container is started EXACTLY ONCE for the entire test run
    let container = if let Some(c) = POSTGRES_CONTAINER.get() {
        c
    } else {
        // Spin up a fresh Postgres Docker container
        let started_container = Postgres::default()
            .with_user("postgres")
            .with_password("postgres")
            .start()
            .await
            .unwrap();

        let _ = POSTGRES_CONTAINER.set(started_container);
        POSTGRES_CONTAINER.get().unwrap()
    };

    // 2. Fetch the dynamic port Docker assigned to this container
    let host = container.get_host().await.unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();

    // Base connection string to the default 'postgres' management DB
    let base_url = format!("postgres://postgres:postgres@{}:{}/postgres", host, port);

    // 3. Generate a completely unique database name for THIS specific test execution
    let unique_db_name = format!("test_db_{}", Uuid::new_v4().simple());

    // Connect to the main instance to provision our new isolated test database
    let mut conn = PgConnection::connect(&base_url).await.unwrap();
    conn.execute(format!("CREATE DATABASE \"{}\";", unique_db_name).as_str())
        .await
        .unwrap();

    // 4. Connect to our newly created, isolated database
    let isolated_db_url = format!("postgres://postgres:postgres@{}:{}/{}", host, port, unique_db_name);
    let pool = PgPool::connect(&isolated_db_url).await.unwrap();

    // 5. Run your SQLx migrations to build schemas/tables for this test
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .unwrap();

    // Return the ready-to-use isolated pool
    pool
}
