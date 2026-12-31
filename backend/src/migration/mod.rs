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
mod m20261213_023_cage_lot_positions;
mod m20261214_024_cage_lot_many_items;
mod m20261217_028_work_center_layout;
mod m20261219_031_work_order_statuses;
mod m20261219_033_work_order_todo;
mod m20261220_035_step_routing;
mod m20261220_036_create_tools;
mod m20261220_038_work_station_is_cabinet;
mod m20261224_040_create_equipment;
mod m20261224_042_instance_cage_lot;
mod m20261226_043_step_authoring;
// Registered last in the Migrator vector, after the data migrations — a schema
// change that must run after the seeds; see the file header.
mod m20261214_026_drop_item_lot_number;

// Data migrations: seed/reference data inserts.
// These ALWAYS run last, after all schema migrations have been applied.
mod d20250101_001_db_seed_data;
mod d20250602_005_bom_seed_data;
mod d20261206_008_seed_cots_vendors;
mod d20261206_010_backfill_cots_website_urls;
mod d20261207_012_seed_purchased_assets;
mod d20261208_015_seed_rocket_factory;
mod d20261212_017_seed_inventory;
mod d20261213_019_seed_engine_subtree;
mod d20261213_020_seed_first_stage_vehicle;
mod d20261213_021_seed_inventory_alignment;
mod d20261213_022_seed_cages;
mod d20261214_025_seed_lot_assignments;
mod d20261215_027_seed_cad_drawings;
mod d20261217_029_seed_equipment_assets;
mod d20261217_030_seed_work_centers;
mod d20261219_032_seed_work_orders;
mod d20261219_034_seed_work_instructions;
mod d20261220_037_seed_tools;
mod d20261220_039_seed_cabinets;
mod d20261224_041_seed_equipment;
mod d20261226_044_backfill_step_tools;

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
            Box::new(m20261213_023_cage_lot_positions::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261214_024_cage_lot_many_items::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261217_028_work_center_layout::Migration) as Box<dyn MigrationTrait>,
            Box::new(m20261219_031_work_order_statuses::Migration) as Box<dyn MigrationTrait>,
            // Runs before the data migrations so the step-routing columns exist
            // when d034 seeds and tags steps.
            Box::new(m20261220_035_step_routing::Migration) as Box<dyn MigrationTrait>,
            // Creates the tools registry before d037 seeds it from the steps.
            Box::new(m20261220_036_create_tools::Migration) as Box<dyn MigrationTrait>,
            // Adds work_stations.is_cabinet (spec round 3c) — cabinets are
            // station rows, so the column rides the existing table.
            Box::new(m20261220_038_work_station_is_cabinet::Migration) as Box<dyn MigrationTrait>,
            // Creates the equipment registry (spec 2026-12-24) and retires
            // work_station_assets, which it replaces.
            Box::new(m20261224_040_create_equipment::Migration) as Box<dyn MigrationTrait>,
            // Bins an unplaced instance: `equipment` and `tools` gain
            // `inventory_lot_id`. Registered here rather than with m026 so the
            // column exists before d041 assigns the spares' lot.
            Box::new(m20261224_042_instance_cage_lot::Migration) as Box<dyn MigrationTrait>,
            // Step authoring (spec 2026-12-26): step_tools join, deliver-to
            // column, asset FK + NOT NULL. Before the seeds so d044 can
            // backfill into the fresh table/column.
            Box::new(m20261226_043_step_authoring::Migration) as Box<dyn MigrationTrait>,
            // ── Data migrations (seed/reference data — always runs last) ──
            Box::new(d20250101_001_db_seed_data::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20250602_005_bom_seed_data::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261206_008_seed_cots_vendors::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261206_010_backfill_cots_website_urls::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261207_012_seed_purchased_assets::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261208_015_seed_rocket_factory::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261212_017_seed_inventory::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261213_019_seed_engine_subtree::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261213_020_seed_first_stage_vehicle::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261213_021_seed_inventory_alignment::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261213_022_seed_cages::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261214_025_seed_lot_assignments::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261215_027_seed_cad_drawings::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261217_029_seed_equipment_assets::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261217_030_seed_work_centers::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261219_032_seed_work_orders::Migration) as Box<dyn MigrationTrait>,
            // m033 runs after the data migrations so its new `work_order_id`
            // column exists before d034 attaches seeded instructions; its
            // `todo` enum value is only used by rows created after this pass.
            Box::new(m20261219_033_work_order_todo::Migration) as Box<dyn MigrationTrait>,
            Box::new(d20261219_034_seed_work_instructions::Migration) as Box<dyn MigrationTrait>,
            // Cabinets first: d037 pins every tool instance into one, so the
            // closets have to exist before the registry is derived.
            Box::new(d20261220_039_seed_cabinets::Migration) as Box<dyn MigrationTrait>,
            // Derives the tools registry from the steps' own required_tools text.
            Box::new(d20261220_037_seed_tools::Migration) as Box<dyn MigrationTrait>,
            // Backfills step_tools + deliver-to for the seeded steps — after
            // d037 so the registry rows it matches against exist.
            Box::new(d20261226_044_backfill_step_tools::Migration) as Box<dyn MigrationTrait>,
            // Equipment instances: resolves against d030's stations and d029's
            // assets, so it has to run after both.
            Box::new(d20261224_041_seed_equipment::Migration) as Box<dyn MigrationTrait>,
            // A schema migration deliberately placed after the data migrations:
            // the seeds insert `inventory_items.lot_number` and d025 matches on
            // it, so the column drop must run last. See the file header.
            Box::new(m20261214_026_drop_item_lot_number::Migration) as Box<dyn MigrationTrait>,
        ]
        .into_iter()
        .collect()
    }
}
