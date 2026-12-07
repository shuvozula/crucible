/// Adds `website_url` to `vendors` so the Add-Asset wizard's Buy flow can
/// build its vendor list from the `vendors` table and link each vendor's
/// storefront (spec: docs/add-asset-wizard.md §3.c — "jump into the vendor
/// site"). Nullable: vendors without a known site fall back to a web-search
/// link in the wizard.
///
/// The COTS URL backfill lives in `d20261206_010_backfill_cots_website_urls`
/// because data migrations must run after the vendor seed rows exist.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE vendors ADD COLUMN IF NOT EXISTS website_url VARCHAR(500);",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE vendors DROP COLUMN IF EXISTS website_url;",
        )
        .await?;
        Ok(())
    }
}