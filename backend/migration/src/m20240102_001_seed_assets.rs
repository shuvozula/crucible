use sea_orm_migration::prelude::*;

use crate::exec_raw_sql;
use crate::migration_trait;

/// Seeds the assets table with 14 fixture rows — one for each AssetStatus.
/// Ordered by category: Part Design → Order and Serialization → Production.

// ── Seed data (defined here, schema_util is agnostic) ───────────────

/// One row of asset seed data.
struct SeedAsset {
    asset_code: &'static str,
    name: &'static str,
    category: Option<&'static str>,
    unit_of_measure: Option<&'static str>,
    status: &'static str,
    description: Option<&'static str>,
}

/// All 14 seed assets grouped by category.
const SEED_ASSETS: &[SeedAsset] = &[
    // Part Design (5)
    SeedAsset { asset_code: "ASSET-001", name: "Part Design Template", category: Some("part_design"), unit_of_measure: Some("units"), status: "design_draft", description: Some("Default template for new part designs") },
    SeedAsset { asset_code: "ASSET-002", name: "Engineering Review Model A", category: Some("part_design"), unit_of_measure: Some("units"), status: "design_under_review", description: Some("Awaiting engineering review for approval") },
    SeedAsset { asset_code: "ASSET-003", name: "Prototype Build Alpha", category: Some("part_design"), unit_of_measure: Some("units"), status: "released_as_prototype", description: Some("Physical prototype ready for testing") },
    SeedAsset { asset_code: "ASSET-004", name: "Production Release Candidate", category: Some("part_design"), unit_of_measure: Some("units"), status: "released_to_production", description: Some("Design finalized and released to production floor") },
    SeedAsset { asset_code: "ASSET-005", name: "Legacy Component EOL", category: Some("part_design"), unit_of_measure: Some("units"), status: "obsolete_design", description: Some("Discontinued — no longer used in current designs") },
    // Order and Serialization (3)
    SeedAsset { asset_code: "ASSET-006", name: "Batch 2024-Q1 Scheduled", category: Some("order_serialization"), unit_of_measure: Some("batch"), status: "planned_scheduled", description: Some("Scheduled for production in Q1 2024") },
    SeedAsset { asset_code: "ASSET-007", name: "Kit Order #1542 Allocated", category: Some("order_serialization"), unit_of_measure: Some("kit"), status: "kitted_allocated", description: Some("Components kitted and allocated to order") },
    SeedAsset { asset_code: "ASSET-008", name: "Serial Batch XJ-9000", category: Some("order_serialization"), unit_of_measure: Some("serial"), status: "serialized_for_pre_production", description: Some("Serialized and ready for pre-production phase") },
    // Production (6)
    SeedAsset { asset_code: "ASSET-009", name: "Line A Queue Position 3", category: Some("production"), unit_of_measure: Some("units"), status: "queued_for_production", description: Some("Waiting in production queue on Line A") },
    SeedAsset { asset_code: "ASSET-010", name: "Active Build Unit 42", category: Some("production"), unit_of_measure: Some("unit"), status: "work_in_progress", description: Some("Currently being manufactured on assembly line") },
    SeedAsset { asset_code: "ASSET-011", name: "Defect Report DR-2287", category: Some("production"), unit_of_measure: Some("unit"), status: "non_conformance", description: Some("Failed quality inspection — non-conformance logged") },
    SeedAsset { asset_code: "ASSET-012", name: "Rework Station RS-5", category: Some("production"), unit_of_measure: Some("unit"), status: "rework", description: Some("Undergoing rework process to meet specifications") },
    SeedAsset { asset_code: "ASSET-013", name: "QC Final Inspection #88", category: Some("production"), unit_of_measure: Some("batch"), status: "quality_tests", description: Some("Awaiting final quality control testing") },
    SeedAsset { asset_code: "ASSET-014", name: "Completed Batch CJ-2024-001", category: Some("production"), unit_of_measure: Some("batch"), status: "completed", description: Some("Successfully completed all production and QC steps") },
];

#[derive(DeriveMigrationName)]
pub struct Migration;

migration_trait!(Migration);

impl Migration {
    async fn do_up(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        for asset in SEED_ASSETS {
            let query = build_insert_sql(asset);
            exec_raw_sql(manager, &query).await?;
        }
        Ok(())
    }

    async fn do_down(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        exec_raw_sql(manager, "DELETE FROM assets").await
    }
}

/// Build a raw SQL INSERT statement for one seed asset.
/// Column names match the initial schema table definition.
fn build_insert_sql(asset: &SeedAsset) -> String {
    let cat = asset.category.map(|v| format!("'{v}'")).unwrap_or_else(|| "NULL".to_string());
    let uom = asset.unit_of_measure.map(|v| format!("'{v}'")).unwrap_or_else(|| "NULL".to_string());
    let desc = asset.description.map(|v| format!("'{v}'")).unwrap_or_else(|| "NULL".to_string());

    format!(
        "INSERT INTO assets (asset_code, name, category, unit_of_measure, status, description) \
         VALUES ('{}', '{}', {}, {}, '{}', {})",
        asset.asset_code,
        asset.name,
        cat,
        uom,
        asset.status,
        desc,
    )
}
