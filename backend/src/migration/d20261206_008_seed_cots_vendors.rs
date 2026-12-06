/// Seeds the three COTS vendors named in the Add-Asset wizard spec
/// (docs/add-asset-wizard.md §3.b): Amazon, NewEgg, McMaster-Carr.
///
/// Idempotent: each row is only inserted when a vendor with that (case-
/// insensitive) name is not already present. The rollback only removes a COTS
/// vendor when no asset references it — `assets.vendor_id` has an
/// `ON DELETE CASCADE` FK, so a blind DELETE would take assets with it.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

const COTS_VENDORS: &[(&str, &str)] = &[
    ("Amazon", "COTS marketplace vendor — amazon.com"),
    ("NewEgg", "COTS electronics marketplace vendor — newegg.com"),
    ("McMaster-Carr", "COTS industrial supply vendor — mcmaster.com"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (name, description) in COTS_VENDORS {
            let lower = name.to_lowercase();
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO vendors (vendor_name, description, approved_vendor)
                    SELECT '{name}', '{description}', TRUE
                    WHERE NOT EXISTS (
                        SELECT 1 FROM vendors WHERE LOWER(vendor_name) = '{lower}'
                    );
                    "#,
                ),
            )
            .await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"
            DELETE FROM vendors v
            WHERE LOWER(v.vendor_name) IN ('amazon', 'newegg', 'mcmaster-carr')
              AND NOT EXISTS (
                  SELECT 1 FROM assets a WHERE a.vendor_id = v.id
              );
            "#,
        )
        .await?;

        Ok(())
    }
}
