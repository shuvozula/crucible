/// Seeds the **first-stage assembly** and the top-level **vehicle** BOM —
/// Task 3 of the full-rocket reseed (spec:
/// `docs/specs/2026-12-13-full-rocket-dataset-spec.md`). Plants 10 assets
/// (`ASSET-058` vehicle + `ASSET-078..086` first stage: 6 make + 4 purchased),
/// 6 BOMs, 16 BOM items, and one zero-quantity inventory row per asset.
///
/// Builds on d015 (upper stage) and d019 (engine subtree). The vehicle BOM
/// (`ASSET-058`) claims the new First-Stage Assembly and the existing Rocket
/// Upper Stage (`ASSET-048`); the engine section (`ASSET-081`) claims the
/// in-house engine (`ASSET-059`, d019). Reuses `ASSET-024` (Stage Separation
/// Nut) and `ASSET-028` (Servo Motor) as leaves — referenced, never re-inserted.
/// The Factory Floor Control Station (`ASSET-055`) stays a standalone second
/// top-level tree.
///
/// House discipline (d015/d017/d019): const arrays + `exec_raw_sql`, resolve by
/// code (never hardcoded ids), `ON CONFLICT DO NOTHING`, idempotent, `down()`
/// enumerates exactly the codes inserted. All four purchased first-stage leaves
/// are priced (the four unpriced leaves stay in d019's engine subtree); Task 4
/// (`d20261213_021`) raises the stocked counts and plants their lots.
///
/// Roll-up invariants: no BOM lists its own subject; every make asset owns a BOM.
/// After this migration the tree has exactly two roots — `ASSET-058` (Rocket)
/// and `ASSET-055` (Factory Floor Control Station) — and no orphans.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Timestamps stagger from one shared counter so the relative
        // "Created ... ago" columns show varied labels (same trick as d015).
        let mut ago = 500;

        // ── 1. Purchased assets (first-stage hardware) ──────────────────────
        for (code, name, uom, vendor, cost, status, description) in PURCHASED_ASSETS {
            let cost_sql = match cost {
                Some(c) => format!("'{c}'"),
                None => "NULL".to_string(),
            };
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, unit_cost, product_url, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'order_serialization',
                        (SELECT id FROM unit_of_measures WHERE code = '{uom}'), NULL, NULL,
                        '{status}'::asset_status_type,
                        'buy'::procurement_type_enum,
                        COALESCE(
                            (SELECT id FROM vendors WHERE vendor_name = '{vendor}' ORDER BY id LIMIT 1),
                            (SELECT id FROM vendors WHERE approved_vendor = TRUE ORDER BY id LIMIT 1)
                        ),
                        NULL, {cost_sql}, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
            ago -= 1;
        }

        // ── 2. Make assets (vehicle + first-stage tree) ─────────────────────
        for (code, name, status, description) in MAKE_ASSETS {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, unit_cost, product_url, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'part_design',
                        (SELECT id FROM unit_of_measures WHERE code = 'EA'), NULL, NULL,
                        '{status}'::asset_status_type,
                        'make'::procurement_type_enum,
                        NULL, NULL, NULL, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
            ago -= 1;
        }

        // ── 2b. Queue the vehicle for the Work-Orders board (spec
        // 2026-12-19): ASSET-058 seeds as released_to_production and would
        // never appear in the sidebar's `queued_for_production` filter.
        // House rule: fix demo seed data in place, never a follow-up migration.
        exec_raw_sql(
            manager,
            r#"
            UPDATE assets
            SET status = 'queued_for_production'::asset_status_type,
                category = 'production',
                updated_at = NOW()
            WHERE asset_code = 'ASSET-058';
            "#,
        )
        .await?;

        // ── 3. One BOM per make asset, named after its subject ────────────────
        for (subject, description, status) in BOM_SEED {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO xboms (asset_id, product_id, version, name, description, effective_date, status, created_by, created_at, updated_at)
                    VALUES (
                        (SELECT id FROM assets WHERE asset_code = '{subject}'), NULL, '1.0',
                        (SELECT name FROM assets WHERE asset_code = '{subject}'),
                        '{description}', NULL, '{status}'::xbom_status_type, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
        }

        // ── 4. BOM line items ───────────────────────────────────────────────
        // sequence_number restarts per subject BOM; no reference designators.
        // Reused leaves (ASSET-024/028) and the claimed existing trees
        // (ASSET-048 upper stage, ASSET-059 engine) appear as components and
        // are resolved by code, never re-inserted.
        let mut seq = 0;
        let mut prev_subject = "";
        for (subject, component, qty, uom, level, notes) in BOM_ITEMS {
            seq = if *subject == prev_subject { seq + 1 } else { 1 };
            prev_subject = subject;
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO xbom_items (xbom_id, component_asset_id, quantity, unit_of_measure_id, bom_level, sequence_number, notes, reference_designator_id)
                    VALUES (
                        (SELECT id FROM xboms WHERE asset_id = (SELECT id FROM assets WHERE asset_code = '{subject}')),
                        (SELECT id FROM assets WHERE asset_code = '{component}'),
                        {qty}, (SELECT id FROM unit_of_measures WHERE code = '{uom}'),
                        '{level}'::bom_level_type, {seq}, '{notes}', NULL
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
        }

        // ── 5. Inventory rows — one per asset, all at zero ──────────────────
        // Same rule as d019: Inventory:Assets is 1:1, so every asset gets a row.
        // All read zero here — the six make assets are built to order; Task 4
        // (`d20261213_021`) raises the four stocked first-stage leaves and plants
        // their lots, so on-hand and lots never disagree at this step.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory (asset_id, quantity, updated_at)
                SELECT id, 0, NOW()
                FROM assets
                WHERE asset_code IN ({codes})
                ON CONFLICT (asset_id) DO NOTHING;
                "#,
                codes = NEW_ASSET_CODES,
            ),
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Inventory, items → BOMs → assets, keyed off the enumerated codes only.
        // The reused leaves (ASSET-024/028) and the claimed existing trees
        // (ASSET-048 upper stage, ASSET-059 engine) are not in the list, so they
        // and their own BOMs survive.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                DELETE FROM inventory WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({codes}));
                DELETE FROM xbom_items WHERE xbom_id IN (
                    SELECT id FROM xboms WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({codes}))
                );
                DELETE FROM xboms WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({codes}));
                DELETE FROM assets WHERE asset_code IN ({codes});
                "#,
                codes = NEW_ASSET_CODES,
            ),
        )
        .await?;

        Ok(())
    }
}

/// The 10 assets this migration inserts (down() deletes exactly these — an
/// enumerated list, not a code range, so a hand-entered asset can never fall
/// inside the rollback). `ASSET-059..077` (engine) belong to Task 2 / d019.
const NEW_ASSET_CODES: &str = "'ASSET-058', 'ASSET-078', 'ASSET-079', 'ASSET-080', 'ASSET-081', \
     'ASSET-082', 'ASSET-083', 'ASSET-084', 'ASSET-085', 'ASSET-086'";

/// (code, name, UOM, vendor, unit_cost, status, description) — the four purchased
/// first-stage leaves. All are priced (unlike d019's four unpriced engine leaves).
const PURCHASED_ASSETS: &[(&str, &str, &str, &str, Option<&str>, &str, &str)] = &[
    ("ASSET-083", "2219 Aluminium Alloy Sheet", "EA", "McMaster-Carr", Some("210.00"), "planned_scheduled", "2219 aluminium alloy sheet for tank domes and barrels"),
    ("ASSET-084", "Cryogenic Tank Insulation", "EA", "McMaster-Carr", Some("88.00"), "planned_scheduled", "Cryogenic insulation for the LOX and fuel tanks"),
    ("ASSET-085", "Titanium Grid Fin Stock", "EA", "McMaster-Carr", Some("340.00"), "planned_scheduled", "Titanium stock for the reentry grid fins"),
    ("ASSET-086", "Engine Mount Ring", "EA", "McMaster-Carr", Some("425.00"), "planned_scheduled", "Structural mount ring interfacing the engine to the airframe"),
];

/// (code, name, status, description) — the six in-house make assets: the vehicle
/// plus the first-stage tree. `unit_cost` stays NULL (costed through the BOM).
const MAKE_ASSETS: &[(&str, &str, &str, &str)] = &[
    ("ASSET-058", "Rocket", "released_to_production", "Full launch vehicle - first stage plus upper stage"),
    ("ASSET-078", "First-Stage Assembly", "released_as_prototype", "Booster stage carrying the tanks, engine section, and grid fins"),
    ("ASSET-079", "LOX Tank", "released_to_production", "Liquid-oxygen tank for the first stage"),
    ("ASSET-080", "Fuel Tank", "released_to_production", "RP-1 fuel tank for the first stage"),
    ("ASSET-081", "Engine Section", "design_under_review", "Structural section carrying the first-stage engine"),
    ("ASSET-082", "Grid Fin Assembly", "design_draft", "Boost-back steering fin with hinge actuators"),
];

/// (subject asset code, BOM description, BOM status) — the six BOMs. The name is
/// the subject asset's name, resolved at insert time.
const BOM_SEED: &[(&str, &str, &str)] = &[
    ("ASSET-058", "Full launch vehicle build", "active"),
    ("ASSET-078", "First-stage assembly build", "active"),
    ("ASSET-079", "LOX tank build", "active"),
    ("ASSET-080", "Fuel tank build", "active"),
    ("ASSET-081", "Engine section build", "draft"),
    ("ASSET-082", "Grid fin assembly build", "draft"),
];

/// (subject asset code, component asset code, qty, UOM, bom_level, notes) — 16
/// lines. ASSET-024/028 are reused d015 leaves; ASSET-048 (upper stage) and
/// ASSET-059 (engine) are existing trees claimed by new BOM items, never re-inserted.
const BOM_ITEMS: &[(&str, &str, i32, &str, &str, &str)] = &[
    // Rocket (vehicle) — claims the first stage and the existing upper stage
    ("ASSET-058", "ASSET-078", 1, "EA", "sub_assembly", "First stage"),
    ("ASSET-058", "ASSET-048", 1, "EA", "sub_assembly", "Upper stage (existing d015 tree)"),
    // First-Stage Assembly
    ("ASSET-078", "ASSET-079", 1, "EA", "sub_assembly", "LOX tank"),
    ("ASSET-078", "ASSET-080", 1, "EA", "sub_assembly", "Fuel tank"),
    ("ASSET-078", "ASSET-081", 1, "EA", "sub_assembly", "Engine section"),
    ("ASSET-078", "ASSET-082", 4, "EA", "sub_assembly", "Boost-back grid fins"),
    ("ASSET-078", "ASSET-024", 24, "EA", "part", "Stage separation nuts (reused d015)"),
    // LOX Tank
    ("ASSET-079", "ASSET-083", 3, "EA", "part", "Tank dome and barrel alloy"),
    ("ASSET-079", "ASSET-084", 1, "EA", "part", "Cryogenic insulation"),
    // Fuel Tank
    ("ASSET-080", "ASSET-083", 3, "EA", "part", "Tank dome and barrel alloy"),
    ("ASSET-080", "ASSET-084", 1, "EA", "part", "Cryogenic insulation"),
    // Engine Section — claims the in-house engine (d019)
    ("ASSET-081", "ASSET-059", 1, "EA", "sub_assembly", "In-house turbo-pump engine"),
    ("ASSET-081", "ASSET-086", 1, "EA", "part", "Engine mount ring"),
    ("ASSET-081", "ASSET-083", 2, "EA", "part", "Mount structure alloy"),
    // Grid Fin Assembly
    ("ASSET-082", "ASSET-085", 2, "EA", "part", "Grid fin titanium stock"),
    ("ASSET-082", "ASSET-028", 2, "EA", "part", "Fin hinge actuators (reused d015)"),
];