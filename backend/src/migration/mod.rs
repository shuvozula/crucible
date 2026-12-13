//! Migration library — consolidated schema for the entire MES.
//!
//! This module provides a single `Migrator` that creates all MES tables
//! and seeds reference data in one pass.

pub use sea_orm_migration::prelude::*;

mod schema_util;

// Schema migrations: create/alter tables, ENUMs, FK constraints, column changes.
mod m20240101_001_consolidated_schema;
mod m20250101_002_bom_prep_schema;
mod m20250601_003_asset_uom_required;
mod m20250602_004_rename_mbom_to_xbom;
mod m20250602_006_xbom_items_fk;
mod m20261206_007_asset_wizard_fields;
mod m20261206_009_vendor_website_url;
mod m20261207_011_xbom_name;
mod m20261207_013_xbom_asset_unique;
mod m20261208_014_xbom_quantity_integer;
mod m20261212_016_inventory;
mod m20261212_018_cages_inventory_lots;

// Data migrations: seed/reference data inserts.
// These ALWAYS run last, after all schema migrations have been applied.
mod d20250101_001_db_seed_data;
mod d20250602_005_bom_seed_data;
mod d20261206_008_seed_cots_vendors;
mod d20261206_010_backfill_cots_website_urls;
mod d20261207_012_seed_purchased_assets;
mod d20261208_015_seed_rocket_factory;
mod d20261212_017_seed_inventory;

// Re-export plumbing at crate root so submodules can access it.
pub use schema_util::exec_raw_sql;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        // Schema migrations first, then data migrations (always last).
        [
            // ── Schema migrations (tables, ENUMs, constraints, column changes) ──
            Box::new(m20240101_001_consolidated_schema::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20250101_002_bom_prep_schema::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20250601_003_asset_uom_required::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20250602_004_rename_mbom_to_xbom::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20250602_006_xbom_items_fk::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261206_007_asset_wizard_fields::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261206_009_vendor_website_url::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261207_011_xbom_name::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261207_013_xbom_asset_unique::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261208_014_xbom_quantity_integer::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261212_016_inventory::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261212_018_cages_inventory_lots::Migration) as Box<dyn MigrationTrait>,
            // ── Data migrations (seed/reference data — always runs last) ──
            Box::new(d20250101_001_db_seed_data::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20250602_005_bom_seed_data::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261206_008_seed_cots_vendors::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261206_010_backfill_cots_website_urls::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261207_012_seed_purchased_assets::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261208_015_seed_rocket_factory::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261212_017_seed_inventory::Migration) as Box<dyn MigrationTrait>,
        ]
        .into_iter()
        .collect()
    }
}
