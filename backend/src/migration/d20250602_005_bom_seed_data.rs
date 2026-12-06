/// Seeds demo BOMs and their line items so the BOMs page has something to render.
///
/// Runs last — after every schema migration (including the xbom rename) and
/// after `d20250101_001_db_seed_data`, so `assets`, `unit_of_measures` and
/// `reference_designators` are all populated by the time this runs.
///
/// Every foreign key is resolved by code rather than by hardcoded id, the same
/// discipline `m20250601_003_asset_uom_required.rs` uses, so the seed does not
/// depend on what autoincrement happened to hand out.
///
/// Timestamps are deliberately staggered across seconds / minutes / days so the
/// relative "Created/Updated ... ago" column shows varied labels on first load.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // ── 1. BOMs ──────────────────────────────────────────────────────
        // BOM 1.0 is never updated (created_at == updated_at), so it renders
        // "Created 2s ago". BOM 2.0 was touched after creation, so it renders
        // "Updated 4m ago". BOM 0.9 is untouched and old, so "Created 5d ago".
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO xboms (asset_id, product_id, version, description, effective_date, status, created_by, created_at, updated_at)
            VALUES
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-004'), NULL, '1.0',
               'Main controller assembly - rev A', NULL, 'active'::xbom_status_type, NULL,
               NOW() - INTERVAL '2 seconds', NOW() - INTERVAL '2 seconds'),
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-006'), NULL, '2.0',
               'Power supply sub-assembly', NULL, 'approved'::xbom_status_type, NULL,
               NOW() - INTERVAL '1 day', NOW() - INTERVAL '4 minutes'),
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-003'), NULL, '0.9',
               'Sensor harness - draft', NULL, 'draft'::xbom_status_type, NULL,
               NOW() - INTERVAL '5 days', NOW() - INTERVAL '5 days');
            "#,
        )
        .await?;

        // ── 2. BOM line items ────────────────────────────────────────────
        // ORDER BY id LIMIT 1 keeps the lookup single-row even if someone has
        // already hand-entered a BOM with a colliding version string.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO xbom_items (xbom_id, component_asset_id, quantity, unit_of_measure_id, bom_level, sequence_number, notes, reference_designator_id)
            VALUES
              -- BOM 1.0: main controller assembly
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-004'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'final_product'::bom_level_type, 1, 'Top-level assembly', (SELECT id FROM reference_designators WHERE designator_code = 'BM-1')),
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-006'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'sub_assembly'::bom_level_type,  2, 'Power supply module', (SELECT id FROM reference_designators WHERE designator_code = 'BM-2')),
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-003'), 4,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,             3, 'Main controller board', (SELECT id FROM reference_designators WHERE designator_code = 'U1')),
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-002'), 12, (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,             4, 'Pull-up resistors 10k', (SELECT id FROM reference_designators WHERE designator_code = 'R1')),
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-001'), 6,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,             5, 'Decoupling capacitors', (SELECT id FROM reference_designators WHERE designator_code = 'C1')),
              -- BOM 2.0: power supply sub-assembly
              ((SELECT id FROM xboms WHERE version = '2.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-007'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'sub_assembly'::bom_level_type, 1, 'Regulator board', (SELECT id FROM reference_designators WHERE designator_code = 'BM-3')),
              ((SELECT id FROM xboms WHERE version = '2.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-008'), 2,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         2, 'Power MOSFETs', (SELECT id FROM reference_designators WHERE designator_code = 'Q1')),
              ((SELECT id FROM xboms WHERE version = '2.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-009'), 8,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         3, 'Rectifier diodes', (SELECT id FROM reference_designators WHERE designator_code = 'D1')),
              ((SELECT id FROM xboms WHERE version = '2.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-010'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         4, 'Inductor 47uH', (SELECT id FROM reference_designators WHERE designator_code = 'L1')),
              -- BOM 0.9: sensor harness (draft)
              ((SELECT id FROM xboms WHERE version = '0.9' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-011'), 3,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type, 1, 'Sensor connector', (SELECT id FROM reference_designators WHERE designator_code = 'J1')),
              ((SELECT id FROM xboms WHERE version = '0.9' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-012'), 2,  (SELECT id FROM unit_of_measures WHERE code = 'IN'), 'part'::bom_level_type,         2, 'Conduit run', (SELECT id FROM reference_designators WHERE designator_code = 'EL-1')),
              ((SELECT id FROM xboms WHERE version = '0.9' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-013'), 5,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         3, 'Shielded cable', (SELECT id FROM reference_designators WHERE designator_code = 'PV-1')),
              ((SELECT id FROM xboms WHERE version = '0.9' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-014'), 4,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         4, 'Panel switches', (SELECT id FROM reference_designators WHERE designator_code = 'SW1'));
            "#,
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"
            DELETE FROM xbom_items WHERE xbom_id IN (
                SELECT id FROM xboms WHERE version IN ('1.0', '2.0', '0.9')
            );
            "#,
        )
        .await?;

        exec_raw_sql(
            manager,
            r#"
            DELETE FROM xboms WHERE version IN ('1.0', '2.0', '0.9');
            "#,
        )
        .await?;

        Ok(())
    }
}