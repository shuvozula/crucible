//! Adds the three production-lane statuses to `work_order_status_type`.
//!
//! The Work-Orders board tracks post-queue progress with its own vocabulary
//! (decision 2026-12-19): work in progress, non-conformance, rework, quality
//! tests, completed. `in_progress` and `completed` already exist in the type;
//! this adds `non_conformance`, `rework` and `quality_tests`. The legacy
//! pre-production values (pending/approved/cancelled) stay for old rows.
//!
//! PG ≥ 12 allows `ADD VALUE` inside a transaction, but the new value cannot
//! be *used* in the same transaction — so the seed that inserts rows carrying
//! these values lives in the next migration (d032), never in this file.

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
            ALTER TYPE work_order_status_type ADD VALUE 'non_conformance';
            ALTER TYPE work_order_status_type ADD VALUE 'rework';
            ALTER TYPE work_order_status_type ADD VALUE 'quality_tests';
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // PostgreSQL cannot remove enum values; leaving the three in place is
        // harmless — the Rust enum simply stops using them.
        Ok(())
    }
}