/// Seeds purchased (Buy) assets so the Order-and-Serialization flow has data
/// to render on first load.
///
/// A Buy asset's lifecycle starts at `order_serialization` / `planned_scheduled`
/// rather than at design, and `POST /api/assets` rejects Buy/Outsource payloads
/// with a NULL `vendor_id` — so these rows must carry a vendor. That is why this
/// is a *data* migration and not an extension of `SEED_ASSETS` in
/// `m20240101_001_consolidated_schema`: the `vendors` table does not exist yet
/// when that schema migration runs, and its rows are seeded by
/// `d20250101_001_db_seed_data` and `d20261206_008_seed_cots_vendors`, both of
/// which run before this one.
///
/// Vendor ids are resolved by name with a fallback to any approved vendor, so
/// the seed still produces valid Buy rows if a COTS vendor row is ever renamed.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (code, name, vendor_name, description) in SEED_PURCHASED_ASSETS {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'order_serialization',
                        (SELECT id FROM unit_of_measures WHERE code = 'EA'), NULL, NULL,
                        'planned_scheduled'::asset_status_type,
                        'buy'::procurement_type_enum,
                        COALESCE(
                            (SELECT id FROM vendors WHERE vendor_name = '{vendor_name}' ORDER BY id LIMIT 1),
                            (SELECT id FROM vendors WHERE approved_vendor = TRUE ORDER BY id LIMIT 1)
                        ),
                        NULL, NOW(), NOW()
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
            DELETE FROM assets WHERE asset_code IN (
                'ASSET-015', 'ASSET-016', 'ASSET-017', 'ASSET-018'
            );
            "#,
        )
        .await?;

        Ok(())
    }
}

const SEED_PURCHASED_ASSETS: &[(&str, &str, &str, &str)] = &[
    (
        "ASSET-015",
        "Purchased Servo Motor SM-220",
        "McMaster-Carr",
        "Cots servo motor purchased for the controller assembly",
    ),
    (
        "ASSET-016",
        "Proximity Sensor PZ-88",
        "McMaster-Carr",
        "Inductive proximity sensor ordered for the harness build",
    ),
    (
        "ASSET-017",
        "Industrial PLC Controller",
        "McMaster-Carr",
        "Programmable logic controller sourced off the shelf",
    ),
    (
        "ASSET-018",
        "Linear Rail Set LR-450",
        "McMaster-Carr",
        "Pre-hardened linear rail set for the enclosure weldment",
    ),
];