//! Adds the `todo` lane status and links work instructions to work orders.
//!
//! Two schema changes for the Work-Orders ToDo flow (spec:
//! `docs/specs/2026-12-19-work-order-todo-and-instructions-design.md`):
//! * `work_order_status_type` gains `todo`, the board lane that precedes
//!   `in_progress` (decision 2026-12-19). PG ≥ 12 allows `ADD VALUE` inside
//!   a transaction, but the value cannot be *used* in the same transaction —
//!   no statement here inserts a row carrying `todo`.
//! * `work_instructions` gains a nullable `work_order_id` FK: work orders
//!   attach catalog instructions by id (the legacy singular
//!   `work_orders.work_instruction_id` stays untouched).
//!
//! Registered after the data migrations (before m026's column drop, which
//! must stay last) so the column exists before d034 seeds and attaches.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"
            ALTER TYPE work_order_status_type ADD VALUE 'todo';
            ALTER TABLE work_instructions
                ADD COLUMN IF NOT EXISTS work_order_id INTEGER
                REFERENCES work_orders(id);
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // PostgreSQL cannot remove enum values; leaving `todo` in place is
        // harmless — the Rust enum simply stops using it. The nullable
        // `work_order_id` column is harmless to leave behind too.
        Ok(())
    }
}