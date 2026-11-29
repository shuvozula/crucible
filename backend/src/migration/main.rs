//! Standalone migration binary for the Crucible database.
//!
//! Connects to the PostgreSQL database described by `DATABASE_URL` (falling back
//! to `POSTGRES_*` environment variables, and finally to the dev-cluster
//! defaults) and runs the SeaORM migrations registered in `migration::Migrator`.
//!
//! Usage:
//!   cargo run --bin migrate up     # apply all pending migrations
//!   cargo run --bin migrate down   # roll back the last applied migration

use crucible_backend::migration::{Migrator, MigratorTrait};
use sea_orm::Database;

#[tokio::main]
async fn main() -> Result<(), String> {
    let command = std::env::args().nth(1).unwrap_or_else(|| "up".to_string());
    let db_url = resolve_database_url();

    eprintln!("[migrate] running '{command}' against {db_url}...");
    let db = Database::connect(db_url)
        .await
        .map_err(|e| format!("failed to connect to database: {e}"))?;

    match command.as_str() {
        "up" => Migrator::up(&db, None)
            .await
            .map_err(|e| format!("migration 'up' failed: {e}"))?,
        "down" => Migrator::down(&db, None)
            .await
            .map_err(|e| format!("migration 'down' failed: {e}"))?,
        other => return Err(format!("unknown command '{other}' (expected 'up' or 'down')")),
    }

    println!("[migrate] '{command}' completed successfully");
    Ok(())
}

/// Resolve the database connection URL from the environment.
///
/// Priority order:
///  1. `DATABASE_URL`, if set.
///  2. `POSTGRES_HOST` / `POSTGRES_PORT` / `POSTGRES_USER` /
///     `POSTGRES_PASSWORD` / `POSTGRES_DB`.
///  3. Dev-cluster defaults matching the `crucible-postgresql-svc` service.
fn resolve_database_url() -> String {
    if let Ok(url) = std::env::var("DATABASE_URL") {
        return url;
    }

    let host = std::env::var("POSTGRES_HOST").unwrap_or_else(|_| "crucible-postgresql-svc".to_string());
    let port = std::env::var("POSTGRES_PORT").unwrap_or_else(|_| "5432".to_string());
    let user = std::env::var("POSTGRES_USER").unwrap_or_else(|_| "crucible_user".to_string());
    let password = std::env::var("POSTGRES_PASSWORD").unwrap_or_else(|_| "crucible-password".to_string());
    let name = std::env::var("POSTGRES_DB").unwrap_or_else(|_| "crucible".to_string());

    format!("postgresql://{user}:{password}@{host}:{port}/{name}")
}
