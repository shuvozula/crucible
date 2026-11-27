pub use sea_orm_migration::prelude::*;

mod schema_util;

mod m20240101_000_initial_schema;
mod m20240102_001_seed_assets;

// Re-export plumbing at crate root so submodules can access it.
pub use schema_util::exec_raw_sql;

// #[macro_export] puts this at the crate root automatically.

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20240101_000_initial_schema::Migration),
            Box::new(m20240102_001_seed_assets::Migration),
        ]
    }
}
