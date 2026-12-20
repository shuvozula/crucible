/// Seeds the in-house turbo-pump fuel-injected **first-stage engine** subtree —
/// Task 2 of the full-rocket reseed (spec:
/// `docs/specs/2026-12-13-full-rocket-dataset-spec.md`). Plants 19 assets
/// (`ASSET-059..077`: 9 make + 10 purchased), 9 BOMs, 27 BOM items, and one
/// zero-quantity inventory row per asset.
///
/// Builds on `d20261208_015` (upper stage + factory floor); this adds the engine
/// that the first stage (Task 3, `d20261213_020`) will claim. Reuses
/// `ASSET-022` (Hex Bolt M6) as a leaf part — referenced, never re-inserted.
///
/// House discipline (d015/d017): const arrays + `exec_raw_sql`, resolve by code
/// (never hardcoded ids), `ON CONFLICT DO NOTHING`, idempotent, `down()`
/// enumerates exactly the codes inserted. Four purchased leaves are deliberately
/// **unpriced** (`unit_cost` NULL — purchase not finalized): `ASSET-072/073/074/077`,
/// so the engine BOM's roll-up shows a partial sum + "· N unpriced" (d015 rule:
/// unpriced ⇒ 0 on hand). Every asset also gets its zero-quantity inventory row
/// here, so the 1:1 inventory:assets invariant holds from this migration on;
/// Task 4 (`d20261213_021`) raises the stocked counts and plants their lots.
///
/// Roll-up invariants: no BOM lists its own subject; every make asset owns a BOM.
/// `ASSET-059` (the engine) is not claimed by a parent BOM until Task 3 plants the
/// engine section — on a fresh DB the migrations run in order, so the final state
/// has no orphans.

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

        // ── 1. Purchased assets (engine hardware + exotic-alloy raw stock) ──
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

        // ── 2. Make assets (the engine tree) ───────────────────────────────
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

        // ── 2b. Queue the production-ready engine assets for the Work-Orders
        // board (spec 2026-12-19): its sidebar lists Make assets that are
        // `queued_for_production`, but ASSET-059/060 seed as released and
        // would never appear. House rule: fix demo seed data by editing the
        // seed file in place, never a follow-up migration.
        exec_raw_sql(
            manager,
            r#"
            UPDATE assets
            SET status = 'queued_for_production'::asset_status_type,
                category = 'production',
                updated_at = NOW()
            WHERE asset_code IN ('ASSET-059', 'ASSET-060');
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
        // Inventory:Assets is 1:1 (`uq_inventory_asset_id`) and the seed's rule
        // is a stock row for every asset, so each engine asset gets one here.
        // They all read zero: the nine make assets are built to order and the
        // four unpriced leaves can't be received. Task 4 (`d20261213_021`)
        // raises the stocked hardware's counts and plants their lots, so on-hand
        // and lots never disagree at this step.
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
        // Inventory, items → BOMs → assets, keyed off the enumerated engine
        // codes only. ASSET-022 (reused leaf) is not in the list, so it survives.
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

/// The 19 engine assets this migration inserts (down() deletes exactly these —
/// an enumerated list, not a code range, so a hand-entered asset can never fall
/// inside the rollback). ASSET-058 (vehicle) and ASSET-078..086 (first stage)
/// belong to Task 3 and are deliberately absent.
const NEW_ASSET_CODES: &str = "'ASSET-059', 'ASSET-060', 'ASSET-061', 'ASSET-062', 'ASSET-063', \
     'ASSET-064', 'ASSET-065', 'ASSET-066', 'ASSET-067', 'ASSET-068', 'ASSET-069', 'ASSET-070', \
     'ASSET-071', 'ASSET-072', 'ASSET-073', 'ASSET-074', 'ASSET-075', 'ASSET-076', 'ASSET-077'";

/// (code, name, UOM, vendor, unit_cost or NULL, status, description). The four
/// NULL-cost rows are the engine's unpriced leaves (purchase not finalized).
const PURCHASED_ASSETS: &[(&str, &str, &str, &str, Option<&str>, &str, &str)] = &[
    ("ASSET-067", "Gimbal Actuator", "EA", "McMaster-Carr", Some("1850.00"), "planned_scheduled", "Thrust-vector control actuator for the engine gimbal"),
    ("ASSET-068", "Main Fuel Valve", "EA", "McMaster-Carr", Some("940.00"), "planned_scheduled", "RP-1 main fuel shutoff valve"),
    ("ASSET-069", "Main Oxidizer Valve", "EA", "McMaster-Carr", Some("980.00"), "planned_scheduled", "LOX main oxidizer shutoff valve"),
    ("ASSET-070", "Ignition System", "EA", "McMaster-Carr", Some("320.00"), "planned_scheduled", "Torch igniter for engine start"),
    ("ASSET-072", "Inconel 718 Alloy Stock", "EA", "McMaster-Carr", None, "planned_scheduled", "Exotic-alloy stock for hot-section parts - purchase not yet finalized"),
    ("ASSET-073", "High-Temp Turbine Bearings", "EA", "McMaster-Carr", None, "planned_scheduled", "Turbopump bearings - purchase not yet finalized"),
    ("ASSET-074", "Seal / Gasket Kit", "EA", "McMaster-Carr", None, "planned_scheduled", "Engine seals and gaskets - purchase not yet finalized"),
    ("ASSET-075", "Plumbing Fittings Assortment", "PK", "McMaster-Carr", Some("76.00"), "kitted_allocated", "Flare and compression fittings for engine plumbing"),
    ("ASSET-076", "Regenerative Cooling Tubing", "FT", "McMaster-Carr", Some("12.40"), "kitted_allocated", "Miniature tubing for regenerative cooling channels"),
    ("ASSET-077", "Turbine Blade Casting", "EA", "McMaster-Carr", None, "planned_scheduled", "Investment-cast turbine blade - purchase not yet finalized"),
];

/// (code, name, status, description) — the nine in-house engine assets.
/// `unit_cost` stays NULL: a make asset is costed through its BOM.
const MAKE_ASSETS: &[(&str, &str, &str, &str)] = &[
    ("ASSET-059", "First-Stage Engine", "released_as_prototype", "In-house turbo-pump fuel-injected engine"),
    ("ASSET-060", "Engine Frame / Thrust Structure", "released_to_production", "Structural frame carrying the thrust path"),
    ("ASSET-061", "Combustion Chamber", "released_as_prototype", "Regeneratively cooled combustion chamber"),
    ("ASSET-062", "Nozzle Assembly", "design_under_review", "Contoured nozzle with regenerative cooling"),
    ("ASSET-063", "Turbopump Assembly", "released_as_prototype", "Turbine-driven fuel and oxidizer pump"),
    ("ASSET-064", "Turbine Wheel", "design_under_review", "Turbopump turbine wheel"),
    ("ASSET-065", "Pump Impeller", "design_under_review", "Turbopump impeller"),
    ("ASSET-066", "Injector", "design_under_review", "Fuel-injected injector plate"),
    ("ASSET-071", "Feed Plumbing / Manifold", "design_under_review", "Engine feed lines and manifolds"),
];

/// (subject asset code, BOM description, BOM status) — the BOM name is its
/// subject asset's name, resolved at insert time.
const BOM_SEED: &[(&str, &str, &str)] = &[
    ("ASSET-059", "Turbo-pump engine build", "approved"),
    ("ASSET-060", "Frame weldment and thrust structure", "active"),
    ("ASSET-061", "Chamber liner and cooling", "approved"),
    ("ASSET-062", "Nozzle contour and cooling", "draft"),
    ("ASSET-063", "Turbopump assembly", "approved"),
    ("ASSET-064", "Turbine wheel build", "draft"),
    ("ASSET-065", "Impeller build", "draft"),
    ("ASSET-066", "Injector plate and ports", "draft"),
    ("ASSET-071", "Feed plumbing rev A", "draft"),
];

/// (subject asset code, component asset code, qty, UOM, bom_level, notes) — 27
/// lines. ASSET-022 is a reused d015 leaf (frame fastening), never re-inserted.
const BOM_ITEMS: &[(&str, &str, i32, &str, &str, &str)] = &[
    // First-Stage Engine
    ("ASSET-059", "ASSET-060", 1, "EA", "sub_assembly", "Thrust structure"),
    ("ASSET-059", "ASSET-061", 1, "EA", "sub_assembly", "Combustion chamber"),
    ("ASSET-059", "ASSET-062", 1, "EA", "sub_assembly", "Nozzle"),
    ("ASSET-059", "ASSET-063", 1, "EA", "sub_assembly", "Turbopump"),
    ("ASSET-059", "ASSET-066", 1, "EA", "sub_assembly", "Injector"),
    ("ASSET-059", "ASSET-067", 1, "EA", "part", "Gimbal actuator"),
    ("ASSET-059", "ASSET-068", 1, "EA", "part", "Main fuel valve"),
    ("ASSET-059", "ASSET-069", 1, "EA", "part", "Main oxidizer valve"),
    ("ASSET-059", "ASSET-070", 1, "EA", "part", "Ignition system"),
    ("ASSET-059", "ASSET-071", 1, "EA", "sub_assembly", "Feed plumbing"),
    // Engine Frame / Thrust Structure
    ("ASSET-060", "ASSET-072", 2, "EA", "part", "Frame alloy stock (unpriced)"),
    ("ASSET-060", "ASSET-022", 4, "PK", "part", "Frame fastening"),
    // Combustion Chamber
    ("ASSET-061", "ASSET-072", 1, "EA", "part", "Chamber liner (unpriced)"),
    ("ASSET-061", "ASSET-076", 20, "FT", "part", "Regen cooling channels"),
    // Nozzle Assembly
    ("ASSET-062", "ASSET-076", 30, "FT", "part", "Nozzle cooling"),
    ("ASSET-062", "ASSET-072", 1, "EA", "part", "Nozzle contour (unpriced)"),
    // Turbopump Assembly
    ("ASSET-063", "ASSET-064", 1, "EA", "sub_assembly", "Turbine wheel"),
    ("ASSET-063", "ASSET-065", 1, "EA", "sub_assembly", "Pump impeller"),
    ("ASSET-063", "ASSET-073", 2, "EA", "part", "Turbopump bearings (unpriced)"),
    // Turbine Wheel
    ("ASSET-064", "ASSET-077", 1, "EA", "part", "Blade casting (unpriced)"),
    ("ASSET-064", "ASSET-072", 1, "EA", "part", "Wheel stock (unpriced)"),
    // Pump Impeller
    ("ASSET-065", "ASSET-072", 1, "EA", "part", "Impeller stock (unpriced)"),
    // Injector
    ("ASSET-066", "ASSET-072", 1, "EA", "part", "Injector plate (unpriced)"),
    ("ASSET-066", "ASSET-075", 8, "PK", "part", "Injector ports"),
    // Feed Plumbing / Manifold
    ("ASSET-071", "ASSET-076", 40, "FT", "part", "Feed lines"),
    ("ASSET-071", "ASSET-075", 12, "PK", "part", "Line fittings"),
    ("ASSET-071", "ASSET-074", 1, "EA", "part", "Seals (unpriced)"),
];