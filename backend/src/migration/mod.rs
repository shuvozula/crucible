//! Migration library — consolidated schema for the entire MES.
//!
//! This module provides a single `Migrator` that creates all MES tables
//! and seeds reference data in one pass.

pub use sea_orm_migration::prelude::*;

mod schema_util;
mod m20240101_001_consolidated_schema;
mod m20250101_002_bom_prep_schema;
mod m20250101_003_seed_data;

// Re-export plumbing at crate root so submodules can access it.
pub use schema_util::exec_raw_sql;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20240101_001_consolidated_schema::Migration),
            Box::new(m20250101_002_bom_prep_schema::Migration),
            Box::new(m20250101_003_seed_data::Migration),
        ]
    }
}
