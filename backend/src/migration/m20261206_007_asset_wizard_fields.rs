/// Adds the fields the Add-Asset wizard needs (spec: docs/add-asset-wizard.md):
///
///   * `cad_drawing` / `cad_drawing_filename` — the CAD drawing BLOB uploaded in
///     the Make flow ("a new table field in Asset.drawings, which will be a BLOB
///     field" in the spec), plus the original file name for downloads/UI.
///   * `unit_cost` / `product_url` — purchased-item cost and the vendor product
///     link pasted back into the wizard in the Buy flow.
///
/// All columns are nullable so existing rows are unaffected.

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
            ALTER TABLE assets ADD COLUMN IF NOT EXISTS cad_drawing BYTEA;
            ALTER TABLE assets ADD COLUMN IF NOT EXISTS cad_drawing_filename VARCHAR(255);
            ALTER TABLE assets ADD COLUMN IF NOT EXISTS unit_cost DECIMAL(20,10);
            ALTER TABLE assets ADD COLUMN IF NOT EXISTS product_url TEXT;
            "#,
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"
            ALTER TABLE assets DROP COLUMN IF EXISTS cad_drawing;
            ALTER TABLE assets DROP COLUMN IF EXISTS cad_drawing_filename;
            ALTER TABLE assets DROP COLUMN IF EXISTS unit_cost;
            ALTER TABLE assets DROP COLUMN IF EXISTS product_url;
            "#,
        )
        .await?;

        Ok(())
    }
}
