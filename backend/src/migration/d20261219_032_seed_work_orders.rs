//! Seeds six Make work orders across three production assets (Work-Orders page
//! demo data: "a few Make work orders, for a couple of assets").
//!
//! Assets: ASSET-058 (Rocket), ASSET-059 (First-Stage Engine), ASSET-060
//! (Engine Frame) — all Make (d019/d020 `MAKE_ASSETS`), none equipment
//! (equipment starts at ASSET-087; d029 owns that range). Statuses spread
//! across all five board lanes so the page renders populated on a fresh DB.
//!
//! Runs after m031 in the Migrator vector (schema list before data list), so
//! the three new enum values exist before these inserts use them — PG forbids
//! using a value added in the same transaction.
//!
//! House discipline: const array + `exec_raw_sql`, resolve asset ids by
//! `asset_code`, idempotent via `WHERE NOT EXISTS` on `work_order_number` (the
//! column has no UNIQUE constraint), `down()` enumerates exactly the numbers
//! inserted.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// (work_order_number, asset_code, quantity, priority, status, notes)
const WORK_ORDERS: &[(&str, &str, i32, &str, &str, &str)] = &[
    ("WO-001", "ASSET-058", 1, "high", "in_progress", "First-stage integration — stage mate underway"),
    ("WO-002", "ASSET-058", 1, "medium", "quality_tests", "Stage structural acceptance tests"),
    ("WO-003", "ASSET-059", 4, "high", "in_progress", "First-stage engine build batch"),
    ("WO-004", "ASSET-059", 1, "medium", "rework", "Turbopump manifold reseal after leak check"),
    ("WO-005", "ASSET-060", 6, "low", "non_conformance", "Engine frame weld porosity flagged by NDT"),
    ("WO-006", "ASSET-060", 6, "medium", "completed", "Engine frame machining batch released to assembly"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Explicit ids in the 9000s: the identity sequence stays at 1, so tests
        // that hardcode small ids (work_orders_service_test uses `id: 1`) still
        // find them free after the seed runs.
        let rows = WORK_ORDERS
            .iter()
            .enumerate()
            .map(|(i, (number, asset, qty, priority, status, notes))| {
                format!(
                    "({}, '{}', '{}', {qty}, '{}', '{status}', '{notes}')",
                    9001 + i,
                    number,
                    asset,
                    priority
                )
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_orders (
                    id, work_order_number, asset_id, quantity, priority, status, notes, created_at, updated_at
                )
                SELECT v.id, v.number, a.id, v.quantity, v.priority, v.status::work_order_status_type, v.notes, NOW(), NOW()
                FROM (VALUES
                    {rows}
                ) AS v(id, number, asset_code, quantity, priority, status, notes)
                JOIN assets a ON a.asset_code = v.asset_code
                WHERE NOT EXISTS (
                    SELECT 1 FROM work_orders wo WHERE wo.work_order_number = v.number
                );
                "#,
            ),
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let numbers = WORK_ORDERS
            .iter()
            .map(|(number, ..)| format!("'{number}'"))
            .collect::<Vec<_>>()
            .join(", ");

        exec_raw_sql(
            manager,
            &format!("DELETE FROM work_orders WHERE work_order_number IN ({numbers});"),
        )
        .await?;

        Ok(())
    }
}