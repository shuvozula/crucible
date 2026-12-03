/// Migration that creates new lookup tables and adds FK constraints for BOM-prep infrastructure.
///
/// Key design principle: **This migration must NOT create any ENUM types.**
/// All ENUM types were created by consolidated_schema; this migration only
/// creates lookup tables and FK constraints that reference those existing ENUMs.
///
/// Tables created: `vendors`, `reference_designators`, `asset_versions`
/// Columns added: `mbom_items.reference_designator_id`, `mbom_items.unit_of_measure_id`
/// FK constraints: 10 total (via raw SQL — no SeaORM builder API for FKs)

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

// ── Iden enums for new lookup tables (SeaORM builder API) ────────────

#[derive(Iden)]
enum Vendors {
    #[iden = "vendors"]
    Table,
    Id,
    VendorName,
    Description,
    ApprovedVendor,
}

#[derive(Iden)]
enum ReferenceDesignators {
    #[iden = "reference_designators"]
    Table,
    Id,
    DesignatorCode,
    Category,
}

#[derive(Iden)]
enum AssetVersions {
    #[iden = "asset_versions"]
    Table,
    Id,
    VersionString,
    FormatType,
    Description,
}

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        self.do_up(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        self.do_down(manager).await
    }
}

impl Migration {
    async fn do_up(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        // ── 1. Create new lookup tables (SeaORM builder API) ──────────────

        // vendors
        manager
            .create_table(
                Table::create()
                    .table(Vendors::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Vendors::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(Vendors::VendorName).string_len(255).not_null())
                    .col(ColumnDef::new(Vendors::Description).text().null())
                    .col(ColumnDef::new(Vendors::ApprovedVendor).boolean().not_null().default(false))
                    .to_owned(),
            )
            .await?;

        // reference_designators
        manager
            .create_table(
                Table::create()
                    .table(ReferenceDesignators::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(ReferenceDesignators::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(ReferenceDesignators::DesignatorCode).string_len(20).not_null())
                    .col(ColumnDef::new(ReferenceDesignators::Category).string_len(50).not_null())
                    .to_owned(),
            )
            .await?;

        // asset_versions
        manager
            .create_table(
                Table::create()
                    .table(AssetVersions::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(AssetVersions::Id).integer().not_null().auto_increment().primary_key())
                    .col(ColumnDef::new(AssetVersions::VersionString).string_len(50).not_null())
                    .col(ColumnDef::new(AssetVersions::FormatType).string_len(20).not_null())
                    .col(ColumnDef::new(AssetVersions::Description).text().null())
                    .to_owned(),
            )
            .await?;

        // ── 2. Add missing columns to existing tables (raw SQL) ─────────────

        exec_raw_sql(manager, "ALTER TABLE mbom_items ADD COLUMN IF NOT EXISTS reference_designator_id INTEGER").await?;
        exec_raw_sql(manager, "ALTER TABLE mbom_items ADD COLUMN IF NOT EXISTS unit_of_measure_id INTEGER").await?;

        // ── 3. Add 10 FK constraints (raw SQL — no SeaORM builder API) ─────

        // assets → vendors
        exec_raw_sql(manager, r#"ALTER TABLE assets ADD CONSTRAINT fk_assets_vendor_id FOREIGN KEY (vendor_id) REFERENCES vendors(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // assets → asset_versions
        exec_raw_sql(manager, r#"ALTER TABLE assets ADD CONSTRAINT fk_assets_version_id FOREIGN KEY (version_id) REFERENCES asset_versions(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // mbom_items → unit_of_measures
        exec_raw_sql(manager, r#"ALTER TABLE mbom_items ADD CONSTRAINT fk_mbom_items_unit_of_measure_id FOREIGN KEY (unit_of_measure_id) REFERENCES unit_of_measures(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // mbom_items → reference_designators
        exec_raw_sql(manager, r#"ALTER TABLE mbom_items ADD CONSTRAINT fk_mbom_items_reference_designator_id FOREIGN KEY (reference_designator_id) REFERENCES reference_designators(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // mbom_items → assets (component_asset_id)
        exec_raw_sql(manager, r#"ALTER TABLE mbom_items ADD CONSTRAINT fk_mbom_items_component_asset_id FOREIGN KEY (component_asset_id) REFERENCES assets(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // quality_control_records → production_runs
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records ADD CONSTRAINT fk_qcr_production_run_id FOREIGN KEY (production_run_id) REFERENCES production_runs(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // quality_control_records → assets
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records ADD CONSTRAINT fk_qcr_asset_id FOREIGN KEY (asset_id) REFERENCES assets(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // quality_control_records → products
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records ADD CONSTRAINT fk_qcr_product_id FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // quality_control_records → suppliers
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records ADD CONSTRAINT fk_qcr_supplier_id FOREIGN KEY (supplier_id) REFERENCES suppliers(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        // quality_control_records → users (inspector)
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records ADD CONSTRAINT fk_qcr_inspector_id FOREIGN KEY (inspector_id) REFERENCES users(id) ON DELETE CASCADE ON UPDATE CASCADE"#).await?;

        Ok(())
    }

    async fn do_down(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        // Drop FK constraints (raw SQL)
        exec_raw_sql(manager, r#"ALTER TABLE assets DROP CONSTRAINT IF EXISTS "fk_assets_vendor_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE assets DROP CONSTRAINT IF EXISTS "fk_assets_version_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE mbom_items DROP CONSTRAINT IF EXISTS "fk_mbom_items_unit_of_measure_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE mbom_items DROP CONSTRAINT IF EXISTS "fk_mbom_items_reference_designator_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE mbom_items DROP CONSTRAINT IF EXISTS "fk_mbom_items_component_asset_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records DROP CONSTRAINT IF EXISTS "fk_qcr_production_run_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records DROP CONSTRAINT IF EXISTS "fk_qcr_asset_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records DROP CONSTRAINT IF EXISTS "fk_qcr_product_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records DROP CONSTRAINT IF EXISTS "fk_qcr_supplier_id""#).await?;
        exec_raw_sql(manager, r#"ALTER TABLE quality_control_records DROP CONSTRAINT IF EXISTS "fk_qcr_inspector_id""#).await?;

        // Drop lookup tables (SeaORM builder API)
        manager
            .drop_table(Table::drop().table(Vendors::Table).if_exists().to_owned().into())
            .await?;

        manager
            .drop_table(Table::drop().table(ReferenceDesignators::Table).if_exists().to_owned().into())
            .await?;

        manager
            .drop_table(Table::drop().table(AssetVersions::Table).if_exists().to_owned().into())
            .await?;

        Ok(())
    }
}
