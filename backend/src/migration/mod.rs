//! Migration library — two consolidated baselines for the entire MES.
//!
//! `schema` creates every table, ENUM, sequence and constraint from a single
//! baseline dump; `data` seeds all reference/demo data. The former 45
//! incremental migrations (m*/d* files) are squashed into these two — the
//! database is always rebuilt from scratch, so their history is gone. See
//! each baseline's header for the deliberate deltas from the old chain.

pub use sea_orm_migration::prelude::*;

mod schema_util;

// The two baselines: schema first, then data — seeds always run last.
#[path = "schema/m20270101_045_consolidated_schema.rs"]
mod m20270101_045_consolidated_schema;
#[path = "data/d20270101_046_consolidated_seed_data.rs"]
mod d20270101_046_consolidated_seed_data;

// Re-export plumbing at crate root so submodules can access it.
pub use schema_util::exec_raw_sql;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        // Schema baseline first, then the data baseline (seeds always last).
        vec![
            Box::new(m20270101_045_consolidated_schema::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20270101_046_consolidated_seed_data::Migration) as Box<dyn MigrationTrait>,
        ]
    }
}
