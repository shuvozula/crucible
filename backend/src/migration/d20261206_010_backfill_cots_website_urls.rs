/// Backfills `website_url` for the three COTS vendors seeded by
/// `d20261206_008_seed_cots_vendors`, so the Add-Asset wizard's Buy flow can
/// link straight to their storefronts.
///
/// Runs as a data migration (last) because it depends on the seed rows; the
/// UPDATE is idempotent and never touches a URL that is already set.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

const COTS_SITE_URLS: &[(&str, &str)] = &[
    ("amazon", "https://www.amazon.com"),
    ("newegg", "https://www.newegg.com"),
    ("mcmaster-carr", "https://www.mcmaster.com"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (name, url) in COTS_SITE_URLS {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    UPDATE vendors SET website_url = '{url}'
                    WHERE LOWER(vendor_name) = '{name}' AND website_url IS NULL;
                    "#,
                ),
            )
            .await?;
        }
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Intentional no-op: `m20261206_009_vendor_website_url`'s down drops
        // the column outright, and the backfilled values are re-derivable
        // from the vendor names — clearing them here would only risk wiping
        // a URL set later.
        Ok(())
    }
}