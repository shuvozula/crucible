/// Seeds the cage catalog — the "d019" the cage-lots design doc's §9 reserved,
/// folded into the full-rocket dataset effort so the cage-lot numbers stay
/// coherent with the planted ledger.
///
/// Three cages + nine cage lots, **all unassigned**: no
/// `inventory_items.inventory_lot_id` points at them (the v2 pre-assignment
/// cut stands; the partial unique index stays untripped). The lot numbers
/// reuse ones the seed already plants — a mix of d017's and d021's — so the
/// Cages page's first paint tells the same story as the Inventory ledger.
///
/// Idempotent: `ON CONFLICT DO NOTHING` on both tables, cages resolved by
/// code, lots by `(cage_id, lot_number)` — never hardcoded ids. `down()`
/// enumerates exactly the codes and pairs inserted.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// `(code, name)` — dataset spec §Cages.
const CAGES: &[(&str, &str)] = &[
    ("CAGE-A1", "Forward bay — structures & fasteners"),
    ("CAGE-A2", "Avionics — ESD-controlled"),
    ("CAGE-B1", "Heavy hardware — brackets & big-ticket"),
];

/// `(cage code, lot number)` — the nine trays, reusing planted lot numbers.
const CAGE_LOTS: &[(&str, &str)] = &[
    ("CAGE-A1", "LOT-24T6-2401"),
    ("CAGE-A1", "LOT-M6-1188"),
    ("CAGE-A1", "LOT-2219-0815"),
    ("CAGE-A2", "LOT-STM32H7-331"),
    ("CAGE-A2", "LOT-NUC-0342"),
    ("CAGE-A2", "LOT-PCBA-0517"),
    ("CAGE-B1", "LOT-FHB-0007"),
    ("CAGE-B1", "LOT-MZ1-0002"),
    ("CAGE-B1", "LOT-TIG-0817"),
];

fn cage_values() -> String {
    CAGES
        .iter()
        .map(|(code, name)| format!("('{}', '{}')", code, name))
        .collect::<Vec<_>>()
        .join(", ")
}

fn lot_values() -> String {
    CAGE_LOTS
        .iter()
        .map(|(code, lot)| format!("('{}', '{}')", code, lot))
        .collect::<Vec<_>>()
        .join(", ")
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO cages (code, name)
                VALUES {cages}
                ON CONFLICT (code) DO NOTHING;

                INSERT INTO inventory_lots (cage_id, lot_number, created_at, updated_at)
                SELECT c.id, v.lot_number, NOW(), NOW()
                FROM (VALUES {lots}) AS v(cage_code, lot_number)
                JOIN cages c ON c.code = v.cage_code
                ON CONFLICT (cage_id, lot_number) DO NOTHING;
                "#,
                cages = cage_values(),
                lots = lot_values(),
            ),
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Lots first, then the cages — the FK cascades, but the seed
        // discipline is to enumerate exactly what `up()` inserted.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                DELETE FROM inventory_lots il
                USING cages c
                WHERE il.cage_id = c.id
                  AND (c.code, il.lot_number) IN (VALUES {lots});

                DELETE FROM cages WHERE code IN ({codes});
                "#,
                lots = lot_values(),
                codes = CAGES
                    .iter()
                    .map(|(code, _)| format!("'{}'", code))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        )
        .await?;

        Ok(())
    }
}