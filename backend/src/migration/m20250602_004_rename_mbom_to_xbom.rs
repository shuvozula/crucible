/// Renames the MBOM schema objects to XBOM:
/// tables `mboms`/`mbom_items`, the `mbom_id` column, the `mbom_status_type`
/// enum, and the FK constraints that reference them.
///
/// The migrations that originally created these objects are deliberately left
/// untouched — they have already run on existing databases, so editing them
/// would be a silent no-op there. Every statement below is guarded, so this is
/// also a no-op on a database built from scratch after the rename (where the
/// old names never existed).

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // ── 1. Tables ────────────────────────────────────────────────────
        // Postgres has no `RENAME TABLE IF EXISTS`; `to_regclass` is the guard.
        // The owned sequences (xboms_id_seq) follow the table automatically.
        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                IF to_regclass('public.mbom_items') IS NOT NULL THEN
                    ALTER TABLE mbom_items RENAME TO xbom_items;
                END IF;
                IF to_regclass('public.mboms') IS NOT NULL THEN
                    ALTER TABLE mboms RENAME TO xboms;
                END IF;
            END
            $$;
            "#,
        )
        .await?;

        // ── 2. Column and enum type ──────────────────────────────────────
        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                IF EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_name = 'xbom_items' AND column_name = 'mbom_id'
                ) THEN
                    ALTER TABLE xbom_items RENAME COLUMN mbom_id TO xbom_id;
                END IF;
                IF EXISTS (SELECT 1 FROM pg_type WHERE typname = 'mbom_status_type') THEN
                    ALTER TYPE mbom_status_type RENAME TO xbom_status_type;
                END IF;
            END
            $$;
            "#,
        )
        .await?;

        // ── 3. FK constraints ────────────────────────────────────────────
        // The first three are named explicitly in m20250101_002_bom_prep_schema;
        // the fourth is Postgres' auto-generated name for the xbom_id FK.
        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_mbom_items_unit_of_measure_id') THEN
                    ALTER TABLE xbom_items RENAME CONSTRAINT fk_mbom_items_unit_of_measure_id TO fk_xbom_items_unit_of_measure_id;
                END IF;
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_mbom_items_reference_designator_id') THEN
                    ALTER TABLE xbom_items RENAME CONSTRAINT fk_mbom_items_reference_designator_id TO fk_xbom_items_reference_designator_id;
                END IF;
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_mbom_items_component_asset_id') THEN
                    ALTER TABLE xbom_items RENAME CONSTRAINT fk_mbom_items_component_asset_id TO fk_xbom_items_component_asset_id;
                END IF;
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'mbom_items_mbom_id_fkey') THEN
                    ALTER TABLE xbom_items RENAME CONSTRAINT mbom_items_mbom_id_fkey TO xbom_items_xbom_id_fkey;
                END IF;
            END
            $$;
            "#,
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Mirror of `up()` reversed: tables first, then the column, then the
        // constraints — each step targets the name the previous step produced.
        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                IF to_regclass('public.xbom_items') IS NOT NULL THEN
                    ALTER TABLE xbom_items RENAME TO mbom_items;
                END IF;
                IF to_regclass('public.xboms') IS NOT NULL THEN
                    ALTER TABLE xboms RENAME TO mboms;
                END IF;
            END
            $$;
            "#,
        )
        .await?;

        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                IF EXISTS (
                    SELECT 1 FROM information_schema.columns
                    WHERE table_name = 'mbom_items' AND column_name = 'xbom_id'
                ) THEN
                    ALTER TABLE mbom_items RENAME COLUMN xbom_id TO mbom_id;
                END IF;
                IF EXISTS (SELECT 1 FROM pg_type WHERE typname = 'xbom_status_type') THEN
                    ALTER TYPE xbom_status_type RENAME TO mbom_status_type;
                END IF;
            END
            $$;
            "#,
        )
        .await?;

        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_xbom_items_unit_of_measure_id') THEN
                    ALTER TABLE mbom_items RENAME CONSTRAINT fk_xbom_items_unit_of_measure_id TO fk_mbom_items_unit_of_measure_id;
                END IF;
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_xbom_items_reference_designator_id') THEN
                    ALTER TABLE mbom_items RENAME CONSTRAINT fk_xbom_items_reference_designator_id TO fk_mbom_items_reference_designator_id;
                END IF;
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_xbom_items_component_asset_id') THEN
                    ALTER TABLE mbom_items RENAME CONSTRAINT fk_xbom_items_component_asset_id TO fk_mbom_items_component_asset_id;
                END IF;
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'xbom_items_xbom_id_fkey') THEN
                    ALTER TABLE mbom_items RENAME CONSTRAINT xbom_items_xbom_id_fkey TO mbom_items_mbom_id_fkey;
                END IF;
            END
            $$;
            "#,
        )
        .await?;

        Ok(())
    }
}