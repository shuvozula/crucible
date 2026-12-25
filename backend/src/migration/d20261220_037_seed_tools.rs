//! Seeds the tools registry from the work-instruction steps' own text, plus a
//! curated common-tool list, and shelves every instance in a cabinet.
//!
//! Every distinct comma-separated phrase in `work_instruction_steps.required_tools`
//! becomes one tool *type* — an `assets` row (reusing any existing asset with the
//! exact name, e.g. a machine already carrying the phrase, else a new one
//! categorized `Tooling` with a generated `TOOL-NNN` code) — and one tool
//! *instance* per center whose steps mention the phrase, each with a generated
//! serial number (`SN-…` drawn by the m036 column DEFAULT from `tool_serial_seq`).
//! Exact trimmed-phrase equality, since substring matching would cross-wire
//! near-twin seed names ("Calibrated torque driver" vs "Calibrated torque
//! wrench"). This is what makes the instruction page's tool bubbles resolve to
//! the instance assigned to the step's own center. Deriving the seed from the
//! steps' text — rather than a hand-kept const list — is what guarantees the two
//! never drift.
//!
//! Three spread rules sit on top, so the floor reads like a shop rather than a
//! step-listing:
//!
//! 1. **`COMMON_TOOLS`** — hand tools every center keeps (screwdrivers,
//!    calipers, a soldering station). This is also what gives WC-COMP, which has
//!    no routed steps, any tools at all. Phrases already used by a step reuse
//!    that asset rather than inventing a near-twin.
//! 2. **`SPARE_SOURCES`** — one spare copy of each center's specialty tools one
//!    center over, so a missing tool is never a trip to another building.
//! 3. **Every instance is shelved** — `work_station_id` names one of the
//!    center's cabinets, taken in code order and alternating by row number.
//!    d039 seeds those and runs first in the Migrator vector; a center left
//!    without one would produce unshelved tools, which `seed_invariant_test`
//!    fails on rather than lets slide.
//!
//! Idempotent: the NOT EXISTS guards make a re-run a no-op. Runs after d034
//! (the steps) and d039 (the cabinets).

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Hand tools every work center keeps on hand, whatever its steps say. Two of
/// these double as step phrases (`soldering kit`, `Calibrated torque wrench`) on
/// purpose — pass 1's find-or-create resolves them to the asset the steps
/// already made, so a center that mentions the tool and one that doesn't share
/// a type instead of growing near-twins.
const COMMON_TOOLS: &[&str] = &[
    "Calibrated torque wrench",
    "Dial calipers",
    "ESD wrist strap",
    "Flat-head screwdriver set",
    "Hex key set",
    "Phillips screwdriver set",
    "Precision pliers",
    "soldering kit",
];

/// (destination center code, source center code) — each destination takes one
/// spare instance of every tool its source's steps mention. WC-COMP has no
/// routed steps, so the pair it sources from contributes nothing; it still
/// receives from WC-WELD. Add a row to retune the shop.
const SPARE_SOURCES: &[(&str, &str)] = &[
    ("WC-WELD", "WC-MACH"),
    ("WC-COMP", "WC-WELD"),
    ("WC-ASSY", "WC-COMP"),
    ("WC-ASSY", "WC-TEST"),
    ("WC-TEST", "WC-ASSY"),
    ("WC-MACH", "WC-TEST"),
];

/// Wraps a phrase list into a `VALUES` clause for `format!`.
fn values_list(phrases: &[&str]) -> String {
    phrases
        .iter()
        .map(|p| format!("('{p}')"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Wraps the spare-source pairs into a `VALUES (dst_code, src_code)` clause.
fn spare_values(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(dst, src)| format!("('{dst}', '{src}')"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let common = values_list(COMMON_TOOLS);
        let spares = spare_values(SPARE_SOURCES);

        // Pass 1: one tool-type asset per missing phrase, over the steps' text
        // UNION the common list. An existing asset with the exact name wins (its
        // page is the right link target);
        // shortcut: TOOL-NNN codes are numbered over the phrases missing this
        // run, so a re-run after a manual delete could reuse a code —
        // harmless, asset_code carries no UNIQUE.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO assets (asset_code, name, category, unit_of_measure_id, created_at, updated_at)
                SELECT 'TOOL-' || lpad(rn::text, 3, '0'),
                       phrase,
                       'Tooling',
                       (SELECT id FROM unit_of_measures WHERE code = 'EA'),
                       NOW(), NOW()
                FROM (
                    SELECT phrase, row_number() OVER (ORDER BY phrase) AS rn
                    FROM (
                        SELECT DISTINCT p.phrase
                        FROM (
                            SELECT btrim(piece) AS phrase
                            FROM work_instruction_steps s,
                                 unnest(string_to_array(s.required_tools, ',')) AS piece
                            WHERE s.required_tools IS NOT NULL
                            UNION ALL
                            SELECT phrase FROM (VALUES {common}) AS c(phrase)
                        ) p
                        WHERE p.phrase <> ''
                          AND NOT EXISTS (SELECT 1 FROM assets a WHERE a.name = p.phrase)
                    ) missing
                ) numbered;
                "#
            ),
        )
        .await?;

        // Pass 2: one instance per (phrase, mentioning center). The lateral
        // join pins each phrase to the same asset pass 1 resolved to — the
        // lowest-id existing one — so reused and created types agree. The SN
        // column DEFAULT draws each instance's serial number. `ord` numbers the
        // rows within each center so the cabinet join below alternates them.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO tools (asset_id, work_center_id, work_station_id)
            SELECT a.id, m.work_center_id, cab.id
            FROM (
                SELECT phrase, work_center_id,
                       row_number() OVER (ORDER BY work_center_id, phrase) AS ord
                FROM (
                    SELECT DISTINCT btrim(piece) AS phrase, s.work_center_id
                    FROM work_instruction_steps s,
                         unnest(string_to_array(s.required_tools, ',')) AS piece
                    WHERE s.required_tools IS NOT NULL
                      AND btrim(piece) <> ''
                      AND s.work_center_id IS NOT NULL
                ) d
            ) m
            JOIN LATERAL (
                SELECT assets.id
                FROM assets
                WHERE assets.name = m.phrase
                ORDER BY assets.id
                LIMIT 1
            ) a ON TRUE
            LEFT JOIN LATERAL (
                SELECT ws.id,
                       row_number() OVER (ORDER BY ws.code) AS cab_rn,
                       count(*) OVER () AS cab_n
                FROM work_stations ws
                WHERE ws.work_center_id = m.work_center_id AND ws.is_cabinet
            ) cab ON cab.cab_rn = ((m.ord - 1) % cab.cab_n) + 1
            WHERE NOT EXISTS (
                SELECT 1 FROM tools x
                WHERE x.asset_id = a.id AND x.work_center_id = m.work_center_id
            );
            "#,
        )
        .await?;

        // Pass 2b: the common list in *every* center — this is what puts tools
        // on a floor with no routed steps (WC-COMP). Same asset resolution and
        // the same guard, so a center that already grew the type from its own
        // steps is left alone.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO tools (asset_id, work_center_id, work_station_id)
                SELECT a.id, wc.id, cab.id
                FROM (
                    SELECT phrase, row_number() OVER (ORDER BY phrase) AS ord
                    FROM (VALUES {common}) AS c(phrase)
                ) cm
                CROSS JOIN work_centers wc
                JOIN LATERAL (
                    SELECT assets.id
                    FROM assets
                    WHERE assets.name = cm.phrase
                    ORDER BY assets.id
                    LIMIT 1
                ) a ON TRUE
                LEFT JOIN LATERAL (
                    SELECT ws.id,
                           row_number() OVER (ORDER BY ws.code) AS cab_rn,
                           count(*) OVER () AS cab_n
                    FROM work_stations ws
                    WHERE ws.work_center_id = wc.id AND ws.is_cabinet
                ) cab ON cab.cab_rn = ((cm.ord - 1) % cab.cab_n) + 1
                WHERE NOT EXISTS (
                    SELECT 1 FROM tools x
                    WHERE x.asset_id = a.id AND x.work_center_id = wc.id
                );
                "#
            ),
        )
        .await?;

        // Pass 2c: one spare of each source center's specialty tools in the
        // paired destination. Runs after 2/2b so the guard sees their rows.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                WITH spare_pairs AS (
                    SELECT DISTINCT btrim(piece) AS phrase, x.dst_code
                    FROM (VALUES {spares}) AS x(dst_code, src_code)
                    JOIN work_centers src ON src.code = x.src_code
                    JOIN work_instruction_steps s ON s.work_center_id = src.id
                    CROSS JOIN LATERAL unnest(string_to_array(s.required_tools, ',')) AS piece
                    WHERE s.required_tools IS NOT NULL
                      AND btrim(piece) <> ''
                ),
                numbered AS (
                    SELECT phrase, dst_code,
                           row_number() OVER (PARTITION BY dst_code ORDER BY phrase) AS ord
                    FROM spare_pairs
                )
                INSERT INTO tools (asset_id, work_center_id, work_station_id)
                SELECT a.id, dst.id, cab.id
                FROM numbered n
                JOIN work_centers dst ON dst.code = n.dst_code
                JOIN LATERAL (
                    SELECT assets.id
                    FROM assets
                    WHERE assets.name = n.phrase
                    ORDER BY assets.id
                    LIMIT 1
                ) a ON TRUE
                LEFT JOIN LATERAL (
                    SELECT ws.id,
                           row_number() OVER (ORDER BY ws.code) AS cab_rn,
                           count(*) OVER () AS cab_n
                    FROM work_stations ws
                    WHERE ws.work_center_id = dst.id AND ws.is_cabinet
                ) cab ON cab.cab_rn = ((n.ord - 1) % cab.cab_n) + 1
                WHERE NOT EXISTS (
                    SELECT 1 FROM tools t
                    WHERE t.asset_id = a.id AND t.work_center_id = dst.id
                );
                "#
            ),
        )
        .await?;

        // Pass 3: one inventory aggregate per Tooling asset, committed rather
        // than free — every instance of it is shelved in a cabinet (pass 2/2b/2c),
        // so on-hand 1 reads as allocated 1 and available 0. Keeps the
        // "every asset has exactly one stock row" seed invariant.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO inventory (asset_id, quantity, quantity_allocated, updated_at)
            SELECT a.id, 1, 1, NOW()
            FROM assets a
            WHERE a.category = 'Tooling'
              AND NOT EXISTS (SELECT 1 FROM inventory i WHERE i.asset_id = a.id);
            "#,
        )
        .await?;

        // Pass 4: one ledger row per Tooling asset, shaped exactly like d029 §3's
        // equipment row — a serial, no supplier lot (a tool is shop equipment, not
        // received raw material) and no cage lot (it stands in a work-center
        // cabinet, not a cage bin). The serial keys off the asset id, since a
        // Tooling asset may be a reused non-`TOOL-` row.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO inventory_items (
                asset_id, quantity, quantity_allocated, serial_number,
                manufacture_date, created_at, updated_at
            )
            SELECT
                a.id, 1, 1, 'TOL-' || lpad(a.id::text, 4, '0') || '-S1',
                NOW() - INTERVAL '45 days', NOW(), NOW()
            FROM assets a
            WHERE a.category = 'Tooling'
              AND NOT EXISTS (
                  SELECT 1 FROM inventory_items ii WHERE ii.asset_id = a.id
              );
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Every tools row is derived from the steps' text (plus the common list)
        // — nothing else lives here. The Tooling-category assets die with the
        // registry; d039's cabinets outlive it and are dropped by their own
        // migration.
        exec_raw_sql(manager, r#"DELETE FROM tools;"#).await?;
        exec_raw_sql(
            manager,
            r#"DELETE FROM assets WHERE category = 'Tooling';"#,
        )
        .await?;
        Ok(())
    }
}