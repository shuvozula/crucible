//! Consolidated data baseline — every demo seed in one file.
//!
//! Replaces the 21 former `d*` seed migrations plus the base seed that
//! `m20240101_001_consolidated_schema` used to carry (units of measure and
//! ASSET-001..014). Each former migration is one `seed_*` method below, run in
//! the original order by `do_up`. Consts, structs and helpers are nested inside
//! their method, so identically named items from different former migrations
//! (`PURCHASED_ASSETS` in d015/d019/d020, `SeededLot` in d017/d021) never
//! collide.
//!
//! Two deliberate differences from the former chain, both forced by the
//! consolidated schema baseline being the FINAL state of the old chain
//! (`m20261214_026` dropped `inventory_items.lot_number` *after* the old seeds
//! ran):
//! * The d017/d021 lot inserts omit the `lot_number` column — lot data lives
//!   in `inventory_lots` (d022) and is assigned to assets by d025 instead.
//! * The m001 base-asset seed wrote `product_id = 0` as a pre-FK sentinel;
//!   those rows are transient (d015 deletes ASSET-001..018), so it now writes
//!   NULL, which the baseline schema's FKs accept.
//!
//! `down()` wipes every seeded table (children first) instead of replaying 21
//! rollbacks — a baseline reset. The former per-migration `down()`s assumed
//! intermediate schema states that no longer exist (d021's deleted by
//! `lot_number`), and no test calls `down()`; the fixture only runs `up`.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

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
        self.seed_000_base_reference_data(manager).await?;
        self.seed_001_db_seed(manager).await?;
        self.seed_005_bom_seed(manager).await?;
        self.seed_008_cots_vendors(manager).await?;
        self.seed_010_cots_urls(manager).await?;
        self.seed_012_purchased_assets(manager).await?;
        self.seed_015_rocket_factory(manager).await?;
        self.seed_017_inventory(manager).await?;
        self.seed_019_engine_subtree(manager).await?;
        self.seed_020_first_stage_vehicle(manager).await?;
        self.seed_021_inventory_alignment(manager).await?;
        self.seed_022_cages(manager).await?;
        self.seed_025_lot_assignments(manager).await?;
        self.seed_027_cad_drawings(manager).await?;
        self.seed_029_equipment_assets(manager).await?;
        self.seed_030_work_centers(manager).await?;
        self.seed_032_work_orders(manager).await?;
        self.seed_034_work_instructions(manager).await?;
        self.seed_039_cabinets(manager).await?;
        self.seed_037_tools(manager).await?;
        self.seed_044_backfill_step_tools(manager).await?;
        self.seed_041_equipment(manager).await?;
        Ok(())
    }

    async fn do_down(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        // Baseline reset: wipe every table the seeds write to, children first.
        exec_raw_sql(
            manager,
            r#"
            DELETE FROM step_tools;
            -- Children before roots: self-FK on parent_step_id.
            DELETE FROM work_instruction_steps WHERE parent_step_id IS NOT NULL;
            DELETE FROM work_instruction_steps;
            DELETE FROM work_instructions;
            DELETE FROM equipment;
            DELETE FROM tools;
            DELETE FROM work_stations;
            DELETE FROM work_centers;
            DELETE FROM inventory_items;
            DELETE FROM inventory_lots;
            DELETE FROM cages;
            DELETE FROM inventory;
            DELETE FROM xbom_items;
            DELETE FROM xboms;
            DELETE FROM work_orders;
            DELETE FROM assets;
            DELETE FROM asset_versions;
            DELETE FROM reference_designators;
            DELETE FROM vendors;
            DELETE FROM unit_of_measures;
            "#,
        )
        .await?;
        Ok(())
    }

    // ── base seed folded in from m20240101_001_consolidated_schema.rs ──
    async fn seed_000_base_reference_data(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        use sea_orm::ActiveValue;
        use sea_orm::ActiveModelTrait;
        use std::string::ToString;
        use crate::models::unit_of_measures::ActiveModel as UomActiveModel;

        // ── Seed data: units of measure (15 entries) ─────────────────────────

        const SEED_UOMS: &[(&str, &str, Option<&str>)] = &[
            ("EA", "Each", Some("Individual item, single piece")),
            ("BX", "Box", Some("A boxed quantity")),
            ("PK", "Pack", Some("Pre-packaged group of items")),
            ("CT", "Carton", Some("A shipping carton")),
            ("PL", "Pallet", Some("A palletized load")),
            ("KG", "Kilogram", Some("Weight in kilograms")),
            ("LB", "Pound", Some("Weight in pounds")),
            ("G", "Gram", Some("Weight in grams")),
            ("MT", "Metric Ton", Some("Weight in metric tons")),
            ("M", "Meter", Some("Length/distance in meters")),
            ("FT", "Foot", Some("Length in feet")),
            ("IN", "Inch", Some("Length in inches")),
            ("MM", "Millimeter", Some("Length in millimeters")),
            ("L", "Liter", Some("Volume in liters")),
            ("ML", "Milliliter", Some("Volume in milliliters")),
        ];

        // ── Seed data: assets (14 entries, all asset_status_type values) ──────

        struct SeedAsset {
            asset_code: &'static str,
            name: &'static str,
            category: Option<&'static str>,
            unit_of_measure: Option<&'static str>,
            status: &'static str,
            description: Option<&'static str>,
        }

        const SEED_ASSETS: &[SeedAsset] = &[
            // Part Design (5)
            SeedAsset { asset_code: "ASSET-001", name: "Part Design Template", category: Some("part_design"), unit_of_measure: Some("EA"), status: "design_draft", description: Some("Default template for new part designs") },
            SeedAsset { asset_code: "ASSET-002", name: "Engineering Review Model A", category: Some("part_design"), unit_of_measure: Some("EA"), status: "design_under_review", description: Some("Awaiting engineering review for approval") },
            SeedAsset { asset_code: "ASSET-003", name: "Prototype Build Alpha", category: Some("part_design"), unit_of_measure: Some("EA"), status: "released_as_prototype", description: Some("Physical prototype ready for testing") },
            SeedAsset { asset_code: "ASSET-004", name: "Production Release Candidate", category: Some("part_design"), unit_of_measure: Some("EA"), status: "released_to_production", description: Some("Design finalized and released to production floor") },
            SeedAsset { asset_code: "ASSET-005", name: "Legacy Component EOL", category: Some("part_design"), unit_of_measure: Some("EA"), status: "obsolete_design", description: Some("Discontinued — no longer used in current designs") },
            // Order and Serialization (3)
            SeedAsset { asset_code: "ASSET-006", name: "Batch 2024-Q1 Scheduled", category: Some("order_serialization"), unit_of_measure: Some("EA"), status: "planned_scheduled", description: Some("Scheduled for production in Q1 2024") },
            SeedAsset { asset_code: "ASSET-007", name: "Kit Order #1542 Allocated", category: Some("order_serialization"), unit_of_measure: Some("EA"), status: "kitted_allocated", description: Some("Components kitted and allocated to order") },
            SeedAsset { asset_code: "ASSET-008", name: "Serial Batch XJ-9000", category: Some("order_serialization"), unit_of_measure: Some("EA"), status: "serialized_for_pre_production", description: Some("Serialized and ready for pre-production phase") },
            // Production (6)
            SeedAsset { asset_code: "ASSET-009", name: "Line A Queue Position 3", category: Some("production"), unit_of_measure: Some("EA"), status: "queued_for_production", description: Some("Waiting in production queue on Line A") },
            SeedAsset { asset_code: "ASSET-010", name: "Active Build Unit 42", category: Some("production"), unit_of_measure: Some("EA"), status: "work_in_progress", description: Some("Currently being manufactured on assembly line") },
            SeedAsset { asset_code: "ASSET-011", name: "Defect Report DR-2287", category: Some("production"), unit_of_measure: Some("EA"), status: "non_conformance", description: Some("Failed quality inspection — non-conformance logged") },
            SeedAsset { asset_code: "ASSET-012", name: "Rework Station RS-5", category: Some("production"), unit_of_measure: Some("EA"), status: "rework", description: Some("Undergoing rework process to meet specifications") },
            SeedAsset { asset_code: "ASSET-013", name: "QC Final Inspection #88", category: Some("production"), unit_of_measure: Some("EA"), status: "quality_tests", description: Some("Awaiting final quality control testing") },
            SeedAsset { asset_code: "ASSET-014", name: "Completed Batch CJ-2024-001", category: Some("production"), unit_of_measure: Some("EA"), status: "completed", description: Some("Successfully completed all production and QC steps") },
        ];

        // ═══════════════════════════════════════════════════════════════
        // 5. Seed unit_of_measures (text columns — ActiveModel OK)
        // ═══════════════════════════════════════════════════════════════

        for (code, name, desc) in SEED_UOMS {
            let active_model = UomActiveModel {
                id: ActiveValue::NotSet,
                code: ActiveValue::Set(ToString::to_string(code)),
                name: ActiveValue::Set(ToString::to_string(name)),
                description: ActiveValue::Set(desc.map(String::from)),
                created_at: ActiveValue::Set(chrono::Utc::now().naive_utc()),
                updated_at: ActiveValue::Set(chrono::Utc::now().naive_utc()),
            };
            active_model.insert(manager.get_connection()).await?;
        }

        // ═══════════════════════════════════════════════════════════════
        // 6. Seed asset data — raw SQL with explicit enum casts.
        //    14 columns matching 14 values (id is auto-increment).
        // ═══════════════════════════════════════════════════════════════

        for asset in SEED_ASSETS {
            let uom_id: i32 = asset
                .unit_of_measure
                .and_then(|uom| SEED_UOMS.iter().position(|(c, ..)| *c == uom).map(|i| (i as i32) + 1))
                .unwrap_or(0);

            let description = asset
                .description
                .as_ref()
                .map(|s| format!("'{}'", s.replace("'", "''")))
                .unwrap_or_else(|| "NULL".to_string());
            let category = asset
                .category
                .as_ref()
                .map(|s| format!("'{}'", s.replace("'", "''")))
                .unwrap_or_else(|| "NULL".to_string());
            // Plain status string — PostgreSQL implicitly casts to ENUM
            let status = asset.status;
            let procurement = "'make'::procurement_type_enum";

            exec_raw_sql(
                manager,
                &format!(
                    "INSERT INTO assets (asset_code, name, product_id, description, category, unit_of_measure_id, weight, dimensions, status, procurement_type, vendor_id, version_id, created_at, updated_at) VALUES ('{}', '{}', NULL, {}, {}, {}, NULL, NULL, '{}', {}, NULL, NULL, NOW(), NOW());",
                    asset.asset_code,
                    asset.name,
                    description,
                    category,
                    uom_id,
                    status,
                    procurement,
                ),
            ).await?;
        }

        Ok(())
    }

    // ── from d20250101_001_db_seed_data.rs ──
    async fn seed_001_db_seed(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        use sea_orm::ActiveValue;
        use sea_orm::ActiveModelTrait;
        use std::string::ToString;
        use crate::models::vendors::{ActiveModel as VendorActiveModel};
        use crate::models::reference_designators::{ActiveModel as RefDesignatorActiveModel};
        use crate::models::asset_versions::{ActiveModel as AssetVersionActiveModel};

        // ── Seed data: vendors (10 entries) ────────────────────────────────────
        const SEED_VENDORS: &[(&str, Option<&str>, bool)] = &[
            ("Apex Electronics", Some("Tier-1 electronic component distributor"), true),
            ("Global Components Inc", Some("Industrial electronics and semiconductors"), true),
            ("Pacific Parts Co", Some("Asian supplier for passive components"), true),
            ("Nordic Manufacturing", Some("European mechanical parts supplier"), false),
            ("Summit Supply Chain", Some("Full-service procurement partner"), true),
            ("Atlas Industrial", Some("Heavy machinery and industrial parts"), true),
            ("BlueWave Logistics", Some("Logistics and fulfillment specialist"), false),
            ("Crystal Clear Optics", Some("Precision optical components"), true),
            ("IronForge Metals", Some("Custom metal fabrication"), false),
            ("Zenith Systems", Some("Complete system integration solutions"), true),
        ];

        // ── Seed data: reference designators (60+ entries, 7 categories) ──────
        const SEED_REF_DESIGNATORS: &[(&str, &str)] = &[
            // Electronics - Resistors
            ("R1", "Electronics"), ("R2", "Electronics"), ("R3", "Electronics"),
            ("R4", "Electronics"), ("R5", "Electronics"), ("R10", "Electronics"),
            ("R25", "Electronics"), ("R50", "Electronics"), ("R100", "Electronics"),
            // Electronics - Capacitors
            ("C1", "Electronics"), ("C2", "Electronics"), ("C5", "Electronics"),
            ("C10", "Electronics"), ("C25", "Electronics"), ("C50", "Electronics"),
            ("C100", "Electronics"),
            // Electronics - Inductors
            ("L1", "Electronics"), ("L2", "Electronics"), ("L5", "Electronics"),
            ("L10", "Electronics"), ("L25", "Electronics"), ("L50", "Electronics"),
            // Electronics - Diodes
            ("D1", "Electronics"), ("D2", "Electronics"), ("D5", "Electronics"),
            ("D10", "Electronics"), ("D25", "Electronics"), ("D50", "Electronics"),
            // Electronics - Transistors
            ("Q1", "Electronics"), ("Q2", "Electronics"), ("Q5", "Electronics"),
            ("Q10", "Electronics"), ("Q25", "Electronics"), ("Q50", "Electronics"),
            // Electronics - ICs/Chips
            ("U1", "Electronics"), ("U2", "Electronics"), ("U5", "Electronics"),
            ("U10", "Electronics"), ("U25", "Electronics"), ("U50", "Electronics"),
            ("U100", "Electronics"),
            // Electronics - Connectors
            ("J1", "Electronics"), ("J2", "Electronics"), ("J5", "Electronics"),
            ("J10", "Electronics"), ("J20", "Electronics"), ("J30", "Electronics"),
            // Electronics - Fuses
            ("F1", "Electronics"), ("F2", "Electronics"), ("F5", "Electronics"),
            ("F10", "Electronics"), ("F20", "Electronics"),
            // Electronics - Switches
            ("SW1", "Electronics"), ("SW2", "Electronics"), ("SW5", "Electronics"),
            ("SW10", "Electronics"), ("SW15", "Electronics"), ("SW20", "Electronics"),
            // Electronics - LEDs
            ("LED1", "Electronics"), ("LED2", "Electronics"), ("LED5", "Electronics"),
            ("LED10", "Electronics"), ("LED25", "Electronics"), ("LED50", "Electronics"),
            // Electronics - Buzzers
            ("BZ1", "Electronics"), ("BZ2", "Electronics"), ("BZ5", "Electronics"),
            ("BZ10", "Electronics"),
            // Electronics - Crystal Oscillators
            ("XT1", "Electronics"), ("XT2", "Electronics"), ("XT5", "Electronics"),
            ("XT10", "Electronics"),
            // Mechanical - Bubble Notes/Callouts
            ("BM-1", "Mechanical"), ("BM-2", "Mechanical"), ("BM-5", "Mechanical"),
            ("BM-10", "Mechanical"), ("BM-15", "Mechanical"), ("BM-20", "Mechanical"),
            // Mechanical - Geometric Tolerances
            ("GD-1", "Mechanical"), ("GD-2", "Mechanical"), ("GD-5", "Mechanical"),
            ("GD-10", "Mechanical"), ("GD-15", "Mechanical"), ("GD-20", "Mechanical"),
            // Mechanical - Section Marks
            ("SM-1", "Mechanical"), ("SM-2", "Mechanical"), ("SM-5", "Mechanical"),
            ("SM-10", "Mechanical"),
            // Piping - Piping Valves
            ("PV-1", "Piping"), ("PV-2", "Piping"), ("PV-5", "Piping"),
            ("PV-10", "Piping"), ("PV-20", "Piping"), ("PV-30", "Piping"),
            ("PV-50", "Piping"),
            // Piping - General Valves
            ("VL-1", "Piping"), ("VL-2", "Piping"), ("VL-5", "Piping"),
            ("VL-10", "Piping"), ("VL-20", "Piping"),
            // Piping - Tees/Reducers
            ("PT-1", "Piping"), ("PT-2", "Piping"), ("PT-5", "Piping"),
            ("PT-10", "Piping"), ("PT-20", "Piping"), ("PT-30", "Piping"),
            // Electrical - Conduits
            ("EL-1", "Electrical"), ("EL-2", "Electrical"), ("EL-5", "Electrical"),
            ("EL-10", "Electrical"), ("EL-15", "Electrical"), ("EL-20", "Electrical"),
            // Packaging - Assembly Marks
            ("PA-1", "Packaging"), ("PA-2", "Packaging"), ("PA-5", "Packaging"),
            ("PA-10", "Packaging"), ("PA-15", "Packaging"), ("PA-20", "Packaging"),
            // Hydraulic
            ("HY-1", "Hydraulic"), ("HY-2", "Hydraulic"), ("HY-5", "Hydraulic"),
            ("HY-10", "Hydraulic"), ("HY-20", "Hydraulic"),
            // Pneumatic
            ("PN-1", "Pneumatic"), ("PN-2", "Pneumatic"), ("PN-5", "Pneumatic"),
            ("PN-10", "Pneumatic"), ("PN-20", "Pneumatic"),
        ];

        // ── Seed data: asset versions (format types) ───────────────────────────
        const SEED_ASSET_VERSIONS: &[(&str, &str, Option<&str>)] = &[
            ("v1.0.0", "semver", Some("Initial stable release")),
            ("v1.1.0", "semver", Some("Minor feature update")),
            ("v2.0.0", "semver", Some("Major version")),
            ("feature-auth", "gitflow", Some("Authentication feature branch")),
            ("hotfix-critical", "gitflow", Some("Critical hotfix")),
            ("2024.01", "calendar", Some("January 2024 release")),
            ("2024.12", "calendar", Some("December 2024 release")),
            ("BUILD-001", "build", Some("First build artifact")),
            ("BUILD-002", "build", Some("Second build artifact")),
        ];

        // ── 1. Seed vendors (10 entries) ───────────────────────────────────
        for vendor in SEED_VENDORS {
            let active_model = VendorActiveModel {
                id: ActiveValue::NotSet,
                vendor_name: ActiveValue::Set(ToString::to_string(&vendor.0)),
                description: ActiveValue::Set(vendor.1.map(String::from)),
                approved_vendor: ActiveValue::Set(vendor.2),
                // website_url postdates this migration (m20261206_009);
                // NotSet keeps the seeded column NULL as before.
                website_url: ActiveValue::NotSet,
            };
            active_model.insert(manager.get_connection()).await?;
        }

        // ── 2. Seed reference designators (60+ entries, 7 categories) ──────
        for ref_designator in SEED_REF_DESIGNATORS {
            let active_model = RefDesignatorActiveModel {
                id: ActiveValue::NotSet,
                designator_code: ActiveValue::Set(ToString::to_string(&ref_designator.0)),
                category: ActiveValue::Set(ToString::to_string(&ref_designator.1)),
            };
            active_model.insert(manager.get_connection()).await?;
        }

        // ── 3. Seed asset versions (9 entries, 4 format types) ─────────────
        for av in SEED_ASSET_VERSIONS {
            let active_model = AssetVersionActiveModel {
                id: ActiveValue::NotSet,
                version_string: ActiveValue::Set(ToString::to_string(&av.0)),
                format_type: ActiveValue::Set(ToString::to_string(&av.1)),
                description: ActiveValue::Set(av.2.map(String::from)),
            };
            active_model.insert(manager.get_connection()).await?;
        }

        Ok(())
    }

    // ── from d20250602_005_bom_seed_data.rs ──
    async fn seed_005_bom_seed(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {




        // ── 1. BOMs ──────────────────────────────────────────────────────
        // 13 BOMs. Seven carry an `asset_id` — those are the assets the Assets
        // list marks with the "is a BOM subject" icon, which keys off
        // `xboms.asset_id` alone. The other six are standalone, so both the
        // marked and unmarked states are visible on first load.
        //
        // Versions are unique because the line-item inserts below look BOMs up
        // by version. Timestamps are staggered across seconds / minutes / days
        // so the relative "Created/Updated ... ago" column shows varied labels.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO xboms (asset_id, product_id, version, name, description, effective_date, status, created_by, created_at, updated_at)
            VALUES
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-004'), NULL, '1.0', 'Main Controller Assembly',
               'Main controller assembly - rev A', NULL, 'active'::xbom_status_type, NULL,
               NOW() - INTERVAL '2 seconds', NOW() - INTERVAL '2 seconds'),
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-006'), NULL, '2.0', 'Power Supply Sub-Assembly',
               'Power supply sub-assembly', NULL, 'approved'::xbom_status_type, NULL,
               NOW() - INTERVAL '1 day', NOW() - INTERVAL '4 minutes'),
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-003'), NULL, '0.9', 'Sensor Harness',
               'Sensor harness - draft', NULL, 'draft'::xbom_status_type, NULL,
               NOW() - INTERVAL '5 days', NOW() - INTERVAL '5 days'),
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-001'), NULL, '1.1', 'Part Design Template BOM',
               'Template bill of materials for new part designs', NULL, 'draft'::xbom_status_type, NULL,
               NOW() - INTERVAL '3 days', NOW() - INTERVAL '3 days'),
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-002'), NULL, '2.1', 'Engineering Review Model BOM',
               'Bill of materials still under engineering review', NULL, 'draft'::xbom_status_type, NULL,
               NOW() - INTERVAL '6 days', NOW() - INTERVAL '2 hours'),
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-005'), NULL, '4.0', 'Legacy Component BOM',
               'Discontinued component - retained for service orders', NULL, 'approved'::xbom_status_type, NULL,
               NOW() - INTERVAL '12 days', NOW() - INTERVAL '12 days'),
              ((SELECT id FROM assets WHERE asset_code = 'ASSET-007'), NULL, '5.0', 'Kit Order 1542 BOM',
               'Kitted components allocated to order 1542', NULL, 'active'::xbom_status_type, NULL,
               NOW() - INTERVAL '16 days', NOW() - INTERVAL '1 day'),
              (NULL, NULL, '3.0', 'Enclosure Assembly',
               'Sheet metal enclosure weldment', NULL, 'active'::xbom_status_type, NULL,
               NOW() - INTERVAL '8 days', NOW() - INTERVAL '8 days'),
              (NULL, NULL, '3.1', 'Wiring Harness Rev B',
               'Updated harness routing for rev B panels', NULL, 'active'::xbom_status_type, NULL,
               NOW() - INTERVAL '9 days', NOW() - INTERVAL '9 days'),
              (NULL, NULL, '4.1', 'Control Panel Sub-Assembly',
               'Front panel with indicator lamps and switches', NULL, 'draft'::xbom_status_type, NULL,
               NOW() - INTERVAL '14 days', NOW() - INTERVAL '14 days'),
              (NULL, NULL, '5.1', 'Sensor Mounting Bracket',
               'Machined bracket for the primary sensor mount', NULL, 'active'::xbom_status_type, NULL,
               NOW() - INTERVAL '18 days', NOW() - INTERVAL '18 days'),
              (NULL, NULL, '6.0', 'Thermal Management Assembly',
               'Heatsink and fan assembly for the power stage', NULL, 'approved'::xbom_status_type, NULL,
               NOW() - INTERVAL '21 days', NOW() - INTERVAL '21 days'),
              (NULL, NULL, '0.8', 'Early Harness Concept',
               'Superseded by the 0.9 sensor harness', NULL, 'draft'::xbom_status_type, NULL,
               NOW() - INTERVAL '30 days', NOW() - INTERVAL '30 days');
            "#,
        )
        .await?;

        // ── 2. BOM line items ────────────────────────────────────────────
        // ORDER BY id LIMIT 1 keeps the lookup single-row even if someone has
        // already hand-entered a BOM with a colliding version string.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO xbom_items (xbom_id, component_asset_id, quantity, unit_of_measure_id, bom_level, sequence_number, notes, reference_designator_id)
            VALUES
              -- BOM 1.0: main controller assembly
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-004'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'final_product'::bom_level_type, 1, 'Top-level assembly', (SELECT id FROM reference_designators WHERE designator_code = 'BM-1')),
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-006'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'sub_assembly'::bom_level_type,  2, 'Power supply module', (SELECT id FROM reference_designators WHERE designator_code = 'BM-2')),
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-003'), 4,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,             3, 'Main controller board', (SELECT id FROM reference_designators WHERE designator_code = 'U1')),
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-002'), 12, (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,             4, 'Pull-up resistors 10k', (SELECT id FROM reference_designators WHERE designator_code = 'R1')),
              ((SELECT id FROM xboms WHERE version = '1.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-001'), 6,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,             5, 'Decoupling capacitors', (SELECT id FROM reference_designators WHERE designator_code = 'C1')),
              -- BOM 2.0: power supply sub-assembly
              ((SELECT id FROM xboms WHERE version = '2.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-007'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'sub_assembly'::bom_level_type, 1, 'Regulator board', (SELECT id FROM reference_designators WHERE designator_code = 'BM-3')),
              ((SELECT id FROM xboms WHERE version = '2.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-008'), 2,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         2, 'Power MOSFETs', (SELECT id FROM reference_designators WHERE designator_code = 'Q1')),
              ((SELECT id FROM xboms WHERE version = '2.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-009'), 8,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         3, 'Rectifier diodes', (SELECT id FROM reference_designators WHERE designator_code = 'D1')),
              ((SELECT id FROM xboms WHERE version = '2.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-010'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         4, 'Inductor 47uH', (SELECT id FROM reference_designators WHERE designator_code = 'L1')),
              -- BOM 0.9: sensor harness (draft)
              ((SELECT id FROM xboms WHERE version = '0.9' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-011'), 3,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type, 1, 'Sensor connector', (SELECT id FROM reference_designators WHERE designator_code = 'J1')),
              ((SELECT id FROM xboms WHERE version = '0.9' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-012'), 2,  (SELECT id FROM unit_of_measures WHERE code = 'IN'), 'part'::bom_level_type,         2, 'Conduit run', (SELECT id FROM reference_designators WHERE designator_code = 'EL-1')),
              ((SELECT id FROM xboms WHERE version = '0.9' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-013'), 5,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         3, 'Shielded cable', (SELECT id FROM reference_designators WHERE designator_code = 'PV-1')),
              ((SELECT id FROM xboms WHERE version = '0.9' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-014'), 4,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         4, 'Panel switches', (SELECT id FROM reference_designators WHERE designator_code = 'SW1')),
              -- BOM 3.0: enclosure assembly (standalone — no asset_id)
              ((SELECT id FROM xboms WHERE version = '3.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-009'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'sub_assembly'::bom_level_type, 1, 'Main weldment', (SELECT id FROM reference_designators WHERE designator_code = 'BM-1')),
              ((SELECT id FROM xboms WHERE version = '3.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-012'), 2,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         2, 'Access panels', (SELECT id FROM reference_designators WHERE designator_code = 'PV-1')),
              -- BOM 6.0: thermal management (standalone — no asset_id)
              ((SELECT id FROM xboms WHERE version = '6.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-013'), 1,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'sub_assembly'::bom_level_type, 1, 'Heatsink assembly', (SELECT id FROM reference_designators WHERE designator_code = 'BM-2')),
              ((SELECT id FROM xboms WHERE version = '6.0' ORDER BY id LIMIT 1), (SELECT id FROM assets WHERE asset_code = 'ASSET-014'), 2,  (SELECT id FROM unit_of_measures WHERE code = 'EA'), 'part'::bom_level_type,         2, 'Cooling fans', (SELECT id FROM reference_designators WHERE designator_code = 'BM-3'));
            "#,
        )
        .await?;

        Ok(())
    }

    // ── from d20261206_008_seed_cots_vendors.rs ──
    async fn seed_008_cots_vendors(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        const COTS_VENDORS: &[(&str, &str)] = &[
            ("Amazon", "COTS marketplace vendor — amazon.com"),
            ("NewEgg", "COTS electronics marketplace vendor — newegg.com"),
            ("McMaster-Carr", "COTS industrial supply vendor — mcmaster.com"),
        ];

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

    // ── from d20261206_010_backfill_cots_website_urls.rs ──
    async fn seed_010_cots_urls(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        const COTS_SITE_URLS: &[(&str, &str)] = &[
            ("amazon", "https://www.amazon.com"),
            ("newegg", "https://www.newegg.com"),
            ("mcmaster-carr", "https://www.mcmaster.com"),
        ];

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

    // ── from d20261207_012_seed_purchased_assets.rs ──
    async fn seed_012_purchased_assets(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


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

    // ── from d20261208_015_seed_rocket_factory.rs ──
    async fn seed_015_rocket_factory(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// The 18 seed assets this migration replaces.
        const OLD_ASSET_CODES: &str = "'ASSET-001', 'ASSET-002', 'ASSET-003', 'ASSET-004', 'ASSET-005', \
             'ASSET-006', 'ASSET-007', 'ASSET-008', 'ASSET-009', 'ASSET-010', 'ASSET-011', 'ASSET-012', \
             'ASSET-013', 'ASSET-014', 'ASSET-015', 'ASSET-016', 'ASSET-017', 'ASSET-018'";

        /// The 13 old BOMs, copied from `d20250602_005_bom_seed_data` — the claimed
        /// ones are also caught by the asset-code predicate; the pairs cover the six
        /// standalone BOMs.
        const OLD_BOM_PAIRS: &str = "('Main Controller Assembly', '1.0'), ('Power Supply Sub-Assembly', '2.0'), \
             ('Sensor Harness', '0.9'), ('Part Design Template BOM', '1.1'), ('Engineering Review Model BOM', '2.1'), \
             ('Legacy Component BOM', '4.0'), ('Kit Order 1542 BOM', '5.0'), ('Enclosure Assembly', '3.0'), \
             ('Wiring Harness Rev B', '3.1'), ('Control Panel Sub-Assembly', '4.1'), ('Sensor Mounting Bracket', '5.1'), \
             ('Thermal Management Assembly', '6.0'), ('Early Harness Concept', '0.8')";


        /// (code, name, UOM, vendor, unit_cost or NULL, status, description, weight kg, dimensions)
        const PURCHASED_ASSETS: &[(&str, &str, &str, &str, Option<&str>, &str, &str, &str, &str)] = &[
            ("ASSET-019", "2024-T6 Aluminium Sheet 4x8", "EA", "McMaster-Carr", Some("148.00"), "planned_scheduled", "Aerospace-grade aluminium sheet for the fairing skin and stringers", "16.10", "1220x2440x2mm"),
            ("ASSET-020", "6061 Aluminium Block", "EA", "McMaster-Carr", Some("86.50"), "planned_scheduled", "Machined block stock for the hinge brackets", "8.10", "300x200x50mm"),
            ("ASSET-021", "304 Stainless Sheet", "KG", "McMaster-Carr", Some("4.85"), "planned_scheduled", "Stainless sheet for interstage ring shims", "1.00", "1000x2000x1.5mm"),
            ("ASSET-022", "Hex Bolt M6 (PK/100)", "PK", "McMaster-Carr", Some("8.25"), "kitted_allocated", "Pack of 100 hex bolts for bracket fastening", "0.40", "6x20mm each"),
            ("ASSET-023", "Counterscrew M4 (PK/100)", "PK", "McMaster-Carr", Some("6.40"), "kitted_allocated", "Pack of 100 counterscrews for the stringer skins", "0.15", "4x12mm each"),
            ("ASSET-024", "Stage Separation Nut", "EA", "McMaster-Carr", Some("12.75"), "kitted_allocated", "Separation nut for the stage bolt-up", "0.02", "M12x1.25mm"),
            ("ASSET-025", "Linear Bushing 8mm", "EA", "McMaster-Carr", Some("9.80"), "kitted_allocated", "Linear bushing for hinge bracket travel", "0.05", "15x8x24mm"),
            ("ASSET-026", "Fairing Hinge Pin", "EA", "McMaster-Carr", Some("22.00"), "planned_scheduled", "Hinge pin for fairing half deployment", "0.30", "12mm dia x 150mm"),
            ("ASSET-027", "Titanium Fastener Kit", "EA", "McMaster-Carr", Some("145.00"), "kitted_allocated", "Titanium fastener kit for the upper-stage joints", "0.90", "Assorted 3-8mm"),
            ("ASSET-028", "Servo Motor SM-220", "EA", "McMaster-Carr", Some("310.00"), "planned_scheduled", "Servo actuating the fairing hinges", "0.45", "40x20x38mm"),
            ("ASSET-029", "Structural Epoxy Adhesive Film", "EA", "McMaster-Carr", None, "planned_scheduled", "Bonding film for the stringer skins - purchase not yet finalized", "0.03", "300x400x0.2mm"),
            ("ASSET-030", "STM32H743 Avionics Controller Board", "EA", "NewEgg", Some("24.90"), "planned_scheduled", "STM32H743-based avionics controller board", "0.04", "100x60mm"),
            ("ASSET-031", "Proximity Sensor PZ-88", "EA", "McMaster-Carr", Some("65.00"), "planned_scheduled", "Inductive proximity sensor for stage position", "0.10", "M18x60mm"),
            ("ASSET-032", "Ruggedized Avionics Enclosure", "EA", "Amazon", Some("31.00"), "planned_scheduled", "Ruggedized enclosure for the avionics bay", "1.80", "250x200x100mm"),
            ("ASSET-033", "Ruggedized SSD Module 1TB", "EA", "Amazon", None, "planned_scheduled", "Ruggedized flight SSD - purchase not yet finalized", "0.12", "100x70x15mm"),
            ("ASSET-034", "D-Sub Connector Pack", "PK", "NewEgg", Some("18.60"), "kitted_allocated", "Pack of D-Sub connectors for the harness", "0.25", "Assorted DB-9/DB-25"),
            ("ASSET-035", "Shielded Wire 22AWG", "FT", "Amazon", Some("0.35"), "kitted_allocated", "Shielded 22AWG wire sold by the foot", "0.01", "1.3mm dia"),
            ("ASSET-036", "EMI Ferrite Core Set", "PK", "NewEgg", None, "planned_scheduled", "Ferrite EMI suppression cores - purchase not yet finalized", "0.40", "Clip-on 20x15x10mm"),
            ("ASSET-037", "STM32H7 Nucleo Board", "EA", "NewEgg", Some("17.85"), "planned_scheduled", "STM32H7 Nucleo board for compute node I/O", "0.05", "100x76mm"),
            ("ASSET-038", "STM32F4 PCBA Bare Board", "EA", "NewEgg", Some("42.00"), "planned_scheduled", "STM32F4 PCBA bare board for control electronics", "0.08", "160x100mm"),
            ("ASSET-039", "24-Port Network Switch", "EA", "Amazon", Some("289.00"), "planned_scheduled", "Floor network switch for the control station", "2.50", "440x200x44mm"),
            ("ASSET-040", "Industrial Floor PC (HMI)", "EA", "Amazon", Some("1149.00"), "planned_scheduled", "Industrial HMI PC for the control console", "6.50", "380x300x70mm"),
            ("ASSET-041", "Industrial PLC Controller", "EA", "Amazon", Some("1240.00"), "serialized_for_pre_production", "PLC sequencing the floor control station", "1.20", "120x100x100mm"),
            ("ASSET-042", "Linear Rail Set LR-450", "EA", "McMaster-Carr", Some("215.00"), "planned_scheduled", "Linear rail set for the console gantry", "4.80", "450x20x20mm"),
            ("ASSET-043", "E-Stop Button Module", "EA", "McMaster-Carr", Some("18.75"), "kitted_allocated", "E-stop button module for the console", "0.10", "40mm dia"),
            ("ASSET-044", "Operator Panel Bezel", "EA", "Amazon", None, "planned_scheduled", "Operator panel bezel - purchase not yet finalized", "0.80", "300x200x20mm"),
            ("ASSET-045", "Rack Server 2U", "EA", "Amazon", Some("6499.00"), "serialized_for_pre_production", "2U rack server for the compute node", "30.00", "440x88x650mm"),
            ("ASSET-046", "10GbE Network Card", "EA", "NewEgg", None, "planned_scheduled", "10GbE card for the compute node - purchase not yet finalized", "0.15", "168x78mm"),
            ("ASSET-047", "Mainframe Z1", "EA", "Zenith Systems", Some("1250000.00"), "planned_scheduled", "Stand-alone mainframe - no BOM", "450.00", "800x1000x1600mm"),
        ];

        /// (code, name, status, description) — the ten in-house assets, two top-level
        /// product trees. `unit_cost` stays NULL: a make asset is costed through its
        /// BOM, never at the asset level.
        const MAKE_ASSETS: &[(&str, &str, &str, &str)] = &[
            ("ASSET-048", "Rocket Upper Stage", "released_to_production", "Top-level product: upper stage with fairing"),
            ("ASSET-049", "Fairing Assembly", "released_to_production", "Fairing halves, hinges and actuators"),
            ("ASSET-050", "Fairing Hinge Bracket", "released_as_prototype", "Machined bracket joining the fairing half to its hinge pin"),
            ("ASSET-051", "Interstage Ring", "released_to_production", "Ring joining the upper stage to the interstage"),
            ("ASSET-052", "Interstage Stringer", "design_under_review", "Bonded stringer stiffening the interstage ring"),
            ("ASSET-053", "Stage Avionics Bay", "design_under_review", "Avionics enclosure, boards and harness"),
            ("ASSET-054", "Wiring Harness", "design_draft", "Point-to-point harness for the avionics bay"),
            ("ASSET-055", "Factory Floor Control Station", "released_as_prototype", "Top-level product: floor control station"),
            ("ASSET-056", "Control Console", "design_under_review", "Operator console with HMI and E-stop"),
            ("ASSET-057", "Compute Node", "released_as_prototype", "Server-based compute node for floor control"),
        ];

        /// (subject asset code, BOM description, BOM status) — the BOM name is its
        /// subject asset's name, resolved at insert time.
        const BOM_SEED: &[(&str, &str, &str)] = &[
            ("ASSET-048", "Upper-stage structure, fairing and avionics", "active"),
            ("ASSET-049", "Fairing halves, hinges and actuators", "active"),
            ("ASSET-050", "Bracket weldment and fastening", "approved"),
            ("ASSET-051", "Interstage ring with stringers", "active"),
            ("ASSET-052", "Bonded stringer", "active"),
            ("ASSET-053", "Avionics bay install", "active"),
            ("ASSET-054", "Harness routing rev A", "draft"),
            ("ASSET-055", "Floor control station build", "active"),
            ("ASSET-056", "Console install", "active"),
            ("ASSET-057", "Compute node install", "active"),
        ];

        /// (subject asset code, component asset code, qty, UOM, bom_level, notes)
        const BOM_ITEMS: &[(&str, &str, i32, &str, &str, &str)] = &[
            // Rocket Upper Stage
            ("ASSET-048", "ASSET-049", 1, "EA", "sub_assembly", "Fairing half assembly"),
            ("ASSET-048", "ASSET-051", 1, "EA", "sub_assembly", "Interstage ring joint"),
            ("ASSET-048", "ASSET-053", 1, "EA", "sub_assembly", "Avionics bay install"),
            ("ASSET-048", "ASSET-024", 24, "EA", "part", "Stage bolt-up nuts"),
            ("ASSET-048", "ASSET-027", 2, "EA", "part", "Primary joint fasteners"),
            // Fairing Assembly
            ("ASSET-049", "ASSET-050", 4, "EA", "sub_assembly", "Hinge brackets per half"),
            ("ASSET-049", "ASSET-028", 2, "EA", "part", "Hinge actuators"),
            ("ASSET-049", "ASSET-019", 2, "EA", "part", "Fairing skin sheets"),
            ("ASSET-049", "ASSET-026", 8, "EA", "part", "Hinge pins"),
            // Fairing Hinge Bracket
            ("ASSET-050", "ASSET-020", 1, "EA", "part", "Machined block stock"),
            ("ASSET-050", "ASSET-022", 12, "PK", "part", "Bracket fastening"),
            ("ASSET-050", "ASSET-025", 2, "EA", "part", "Bracket travel bushings"),
            // Interstage Ring
            ("ASSET-051", "ASSET-052", 8, "EA", "sub_assembly", "Ring stiffeners"),
            ("ASSET-051", "ASSET-021", 4, "KG", "part", "Shim sheet"),
            ("ASSET-051", "ASSET-024", 16, "EA", "part", "Ring bolt-up nuts"),
            // Interstage Stringer
            ("ASSET-052", "ASSET-019", 2, "EA", "part", "Stringer skin"),
            ("ASSET-052", "ASSET-023", 24, "PK", "part", "Skin fasteners"),
            ("ASSET-052", "ASSET-029", 1, "EA", "part", "Bonding film (unpriced)"),
            // Stage Avionics Bay
            ("ASSET-053", "ASSET-054", 1, "EA", "sub_assembly", "Bay harness"),
            ("ASSET-053", "ASSET-030", 2, "EA", "part", "Flight controllers"),
            ("ASSET-053", "ASSET-031", 4, "EA", "part", "Position sensors"),
            ("ASSET-053", "ASSET-032", 1, "EA", "part", "Bay enclosure"),
            ("ASSET-053", "ASSET-033", 1, "EA", "part", "Flight storage (unpriced)"),
            // Wiring Harness
            ("ASSET-054", "ASSET-034", 6, "PK", "part", "Harness connectors"),
            ("ASSET-054", "ASSET-035", 250, "FT", "part", "Harness wire"),
            ("ASSET-054", "ASSET-036", 3, "PK", "part", "EMI suppression (unpriced)"),
            // Factory Floor Control Station
            ("ASSET-055", "ASSET-056", 1, "EA", "sub_assembly", "Operator console"),
            ("ASSET-055", "ASSET-057", 2, "EA", "sub_assembly", "Compute nodes"),
            ("ASSET-055", "ASSET-041", 1, "EA", "part", "Floor sequencing"),
            ("ASSET-055", "ASSET-039", 1, "EA", "part", "Floor network"),
            // Control Console
            ("ASSET-056", "ASSET-040", 2, "EA", "part", "HMI panels"),
            ("ASSET-056", "ASSET-042", 2, "EA", "part", "Console gantry rails"),
            ("ASSET-056", "ASSET-043", 4, "EA", "part", "E-stop chain"),
            ("ASSET-056", "ASSET-044", 1, "EA", "part", "Panel bezel (unpriced)"),
            // Compute Node
            ("ASSET-057", "ASSET-045", 1, "EA", "part", "Node server"),
            ("ASSET-057", "ASSET-037", 3, "EA", "part", "Node I/O boards"),
            ("ASSET-057", "ASSET-038", 5, "EA", "part", "Node controllers"),
            ("ASSET-057", "ASSET-046", 2, "EA", "part", "Node network cards (unpriced)"),
        ];

        // ── 1. Delete the old generic seed ────────────────────────────────
        // Items first, then the BOMs (claimed-by-old-asset OR the old
        // name/version pairs — the standalone BOMs have no asset to key off),
        // then the assets. Explicit order is belt-and-braces; the FKs cascade.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                DELETE FROM xbom_items WHERE xbom_id IN (
                    SELECT id FROM xboms WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({old}))
                       OR (name, version) IN (VALUES {pairs})
                );
                DELETE FROM xboms WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({old}))
                   OR (name, version) IN (VALUES {pairs});
                DELETE FROM assets WHERE asset_code IN ({old});
                "#,
                old = OLD_ASSET_CODES,
                pairs = OLD_BOM_PAIRS,
            ),
        )
        .await?;

        // ── 2. Zenith Systems — the mainframe's vendor ───────────────────
        // Idempotent, same shape as d20261206_008_seed_cots_vendors.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO vendors (vendor_name, description, approved_vendor)
            SELECT 'Zenith Systems', 'Mainframe and large-compute vendor', TRUE
            WHERE NOT EXISTS (
                SELECT 1 FROM vendors WHERE LOWER(vendor_name) = 'zenith systems'
            );
            "#,
        )
        .await?;

        // Timestamps stagger from one shared counter so the relative
        // "Created ... ago" columns show varied labels: purchased oldest,
        // then make assets, then BOMs newest. (xbom_items has no timestamp
        // columns, so the item inserts below don't consume the counter.)
        let mut ago = 600;

        // ── 3. Purchased assets (raw material + COTS electronics + floor gear) ──
        for (code, name, uom, vendor, cost, status, description, weight, dimensions) in PURCHASED_ASSETS {
            let cost_sql = match cost {
                Some(c) => format!("'{c}'"),
                None => "NULL".to_string(),
            };
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, unit_cost, product_url, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'order_serialization',
                        (SELECT id FROM unit_of_measures WHERE code = '{uom}'), {weight}, '{dimensions}',
                        '{status}'::asset_status_type,
                        'buy'::procurement_type_enum,
                        COALESCE(
                            (SELECT id FROM vendors WHERE vendor_name = '{vendor}' ORDER BY id LIMIT 1),
                            (SELECT id FROM vendors WHERE approved_vendor = TRUE ORDER BY id LIMIT 1)
                        ),
                        NULL, {cost_sql}, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    );
                    "#,
                ),
            )
            .await?;
            ago -= 1;
        }

        // ── 4. Make assets (the two product trees) ────────────────────────
        for (code, name, status, description) in MAKE_ASSETS {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, unit_cost, product_url, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'part_design',
                        (SELECT id FROM unit_of_measures WHERE code = 'EA'), NULL, NULL,
                        '{status}'::asset_status_type,
                        'make'::procurement_type_enum,
                        NULL, NULL, NULL, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    );
                    "#,
                ),
            )
            .await?;
            ago -= 1;
        }

        // ── 5. One BOM per make asset, named after its subject ────────────
        // `uq_xboms_asset_id` makes the claim unique, so items can resolve
        // their BOM by subject asset code.
        for (subject, description, status) in BOM_SEED {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO xboms (asset_id, product_id, version, name, description, effective_date, status, created_by, created_at, updated_at)
                    VALUES (
                        (SELECT id FROM assets WHERE asset_code = '{subject}'), NULL, '1.0',
                        (SELECT name FROM assets WHERE asset_code = '{subject}'),
                        '{description}', NULL, '{status}'::xbom_status_type, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    );
                    "#,
                ),
            )
            .await?;
        }

        // ── 6. BOM line items ─────────────────────────────────────────────
        // sequence_number restarts per subject BOM; no reference designators
        // (these are structural lines, not board positions).
        let mut seq = 0;
        let mut prev_subject = "";
        for (subject, component, qty, uom, level, notes) in BOM_ITEMS {
            seq = if *subject == prev_subject { seq + 1 } else { 1 };
            prev_subject = subject;
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO xbom_items (xbom_id, component_asset_id, quantity, unit_of_measure_id, bom_level, sequence_number, notes, reference_designator_id)
                    VALUES (
                        (SELECT id FROM xboms WHERE asset_id = (SELECT id FROM assets WHERE asset_code = '{subject}')),
                        (SELECT id FROM assets WHERE asset_code = '{component}'),
                        {qty}, (SELECT id FROM unit_of_measures WHERE code = '{uom}'),
                        '{level}'::bom_level_type, {seq}, '{notes}', NULL
                    );
                    "#,
                ),
            )
            .await?;
        }

        Ok(())
    }

    // ── from d20261212_017_seed_inventory.rs ──
    async fn seed_017_inventory(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {



        /// (asset code, on-hand quantity) — only the non-zero rows. Everything else
        /// falls through to `ELSE 0`, which is where the five unpriced parts land.
        const STOCKED: &[(&str, i32)] = &[
            ("ASSET-019", 24),  // 2024-T6 Aluminium Sheet — 18 needed, sheet stock
            ("ASSET-020", 6),   // 6061 Aluminium Block — 4 needed
            ("ASSET-021", 6),   // 304 Stainless Sheet — 4 KG needed, bulk
            ("ASSET-022", 60),  // Hex Bolt M6 — 48 packs needed
            ("ASSET-023", 240), // Counterscrew M4 — 192 packs needed
            ("ASSET-024", 48),  // Stage Separation Nut — 40 needed
            ("ASSET-025", 12),  // Linear Bushing 8mm — 8 needed
            ("ASSET-026", 8),   // Fairing Hinge Pin — 8 needed, exact
            ("ASSET-027", 2),   // Titanium Fastener Kit — 2 needed, exact
            ("ASSET-028", 2),   // Servo Motor SM-220 — 2 needed, exact
            ("ASSET-030", 3),   // STM32H743 Avionics Board — 2 needed + 1 spare
            ("ASSET-031", 4),   // Proximity Sensor PZ-88 — 4 needed, exact
            ("ASSET-032", 1),   // Ruggedized Avionics Enclosure — 1 needed, exact
            ("ASSET-034", 8),   // D-Sub Connector Pack — 6 needed
            ("ASSET-035", 300), // Shielded Wire 22AWG — 250 FT needed, bulk
            ("ASSET-037", 8),   // STM32H7 Nucleo Board — 6 needed
            ("ASSET-038", 12),  // STM32F4 PCBA Bare Board — 10 needed
            ("ASSET-039", 1),   // 24-Port Network Switch — 1 needed, exact
            ("ASSET-040", 2),   // Industrial Floor PC (HMI) — 2 needed, exact
            ("ASSET-041", 1),   // Industrial PLC Controller — 1 needed, exact
            ("ASSET-042", 2),   // Linear Rail Set LR-450 — 2 needed, exact
            ("ASSET-043", 5),   // E-Stop Button Module — 4 needed
            ("ASSET-045", 2),   // Rack Server 2U — 2 needed, exact
            ("ASSET-047", 1),   // Mainframe Z1 — stand-alone, no BOM, on the floor
            ("ASSET-050", 6),   // Fairing Hinge Bracket — the one stocked MAKE sub-assembly
        ];

        /// One seeded lot. Mirrors `SeedAsset` in `m20240101_001`: a named struct
        /// rather than a seven-field tuple, because four of the fields are optional and
        /// a tuple position tells a reader nothing.
        struct SeededLot {
            asset_code: &'static str,
            quantity: i32,
            license_plate: Option<&'static str>,
            lot_number: Option<&'static str>,
            serial_number: Option<&'static str>,
            supplier_lot_number: Option<&'static str>,
            /// How long ago the lot was produced or received. Drives `manufacture_date`
            /// and, being untouched since, `created_at`/`updated_at` too.
            age_days: i32,
        }

        /// One lot per stocked asset, except where the story needs more: 019 → 12+12 =
        /// 24 (two sheet deliveries), 030 → 1+1+1 = 3 (three serialized boards sharing
        /// one lot). Every asset's lots sum to its `STOCKED` quantity.
        ///
        /// ASSET-030 is the serial-number case — three boards sharing one lot, each
        /// with its own serial and ESD tray. ASSET-050 is the make case: it has a lot
        /// and a plate but no *supplier* lot, because the shop built it.
        const SEEDED_LOTS: &[SeededLot] = &[
            SeededLot { asset_code: "ASSET-019", quantity: 12, license_plate: Some("PLT-24T6-A113"), lot_number: Some("LOT-24T6-2401"), serial_number: None, supplier_lot_number: Some("RM-24T6-8842"), age_days: 60 },
            SeededLot { asset_code: "ASSET-019", quantity: 12, license_plate: Some("PLT-24T6-A114"), lot_number: Some("LOT-24T6-2402"), serial_number: None, supplier_lot_number: Some("RM-24T6-8907"), age_days: 45 },
            SeededLot { asset_code: "ASSET-020", quantity: 6, license_plate: Some("PLT-6061-0031"), lot_number: Some("LOT-6061-3101"), serial_number: None, supplier_lot_number: Some("RM-6061-7714"), age_days: 75 },
            SeededLot { asset_code: "ASSET-021", quantity: 6, license_plate: Some("PLT-304S-0018"), lot_number: Some("LOT-304S-2802"), serial_number: None, supplier_lot_number: Some("RM-304S-8890"), age_days: 70 },
            SeededLot { asset_code: "ASSET-022", quantity: 60, license_plate: Some("BIN-M6-0042"), lot_number: Some("LOT-M6-1188"), serial_number: None, supplier_lot_number: Some("HW-M6-55310"), age_days: 90 },
            SeededLot { asset_code: "ASSET-023", quantity: 240, license_plate: Some("BIN-M4-0043"), lot_number: Some("LOT-M4-1189"), serial_number: None, supplier_lot_number: Some("HW-M4-55311"), age_days: 88 },
            SeededLot { asset_code: "ASSET-024", quantity: 48, license_plate: Some("BIN-SSN-0012"), lot_number: Some("LOT-SSN-0921"), serial_number: None, supplier_lot_number: Some("HW-SSN-4102"), age_days: 85 },
            SeededLot { asset_code: "ASSET-025", quantity: 12, license_plate: Some("BIN-LB8-0007"), lot_number: Some("LOT-LB8-0455"), serial_number: None, supplier_lot_number: Some("HW-LB8-2210"), age_days: 65 },
            SeededLot { asset_code: "ASSET-026", quantity: 8, license_plate: Some("BIN-FHP-0004"), lot_number: Some("LOT-FHP-0117"), serial_number: None, supplier_lot_number: Some("HW-FHP-3308"), age_days: 55 },
            SeededLot { asset_code: "ASSET-027", quantity: 2, license_plate: Some("PLT-TFK-0009"), lot_number: Some("LOT-TFK-0072"), serial_number: None, supplier_lot_number: Some("HW-TFK-6641"), age_days: 50 },
            SeededLot { asset_code: "ASSET-028", quantity: 2, license_plate: Some("PLT-SM2-0015"), lot_number: Some("LOT-SM2-0233"), serial_number: None, supplier_lot_number: Some("EL-SM2-9014"), age_days: 40 },
            SeededLot { asset_code: "ASSET-030", quantity: 1, license_plate: Some("ESD-TRAY-007"), lot_number: Some("LOT-STM32H7-331"), serial_number: Some("SN-STM32H7-0001"), supplier_lot_number: Some("EL-STM32H7-2291"), age_days: 30 },
            SeededLot { asset_code: "ASSET-030", quantity: 1, license_plate: Some("ESD-TRAY-008"), lot_number: Some("LOT-STM32H7-331"), serial_number: Some("SN-STM32H7-0002"), supplier_lot_number: Some("EL-STM32H7-2291"), age_days: 30 },
            SeededLot { asset_code: "ASSET-030", quantity: 1, license_plate: Some("ESD-TRAY-009"), lot_number: Some("LOT-STM32H7-331"), serial_number: Some("SN-STM32H7-0003"), supplier_lot_number: Some("EL-STM32H7-2291"), age_days: 30 },
            SeededLot { asset_code: "ASSET-031", quantity: 4, license_plate: Some("BIN-PZ8-0022"), lot_number: Some("LOT-PZ8-0518"), serial_number: None, supplier_lot_number: Some("EL-PZ8-7723"), age_days: 42 },
            SeededLot { asset_code: "ASSET-032", quantity: 1, license_plate: Some("PLT-RAE-0003"), lot_number: Some("LOT-RAE-0044"), serial_number: None, supplier_lot_number: Some("HW-RAE-5150"), age_days: 35 },
            SeededLot { asset_code: "ASSET-034", quantity: 8, license_plate: Some("BIN-DSUB-0011"), lot_number: Some("LOT-DSUB-0629"), serial_number: None, supplier_lot_number: Some("EL-DSUB-8834"), age_days: 38 },
            SeededLot { asset_code: "ASSET-035", quantity: 300, license_plate: Some("REEL-W22-0006"), lot_number: Some("LOT-W22-1408"), serial_number: None, supplier_lot_number: Some("RM-W22-2261"), age_days: 58 },
            SeededLot { asset_code: "ASSET-037", quantity: 8, license_plate: Some("ESD-TRAY-010"), lot_number: Some("LOT-NUC-0342"), serial_number: None, supplier_lot_number: Some("EL-NUC-6675"), age_days: 28 },
            SeededLot { asset_code: "ASSET-038", quantity: 12, license_plate: Some("ESD-TRAY-011"), lot_number: Some("LOT-PCBA-0517"), serial_number: None, supplier_lot_number: Some("EL-PCBA-4409"), age_days: 25 },
            SeededLot { asset_code: "ASSET-039", quantity: 1, license_plate: Some("PLT-NET-0002"), lot_number: Some("LOT-NET-0088"), serial_number: None, supplier_lot_number: Some("EL-NET-1194"), age_days: 20 },
            SeededLot { asset_code: "ASSET-040", quantity: 2, license_plate: Some("PLT-HMI-0005"), lot_number: Some("LOT-HMI-0121"), serial_number: None, supplier_lot_number: Some("EL-HMI-3327"), age_days: 22 },
            SeededLot { asset_code: "ASSET-041", quantity: 1, license_plate: Some("PLT-PLC-0007"), lot_number: Some("LOT-PLC-0093"), serial_number: None, supplier_lot_number: Some("EL-PLC-5518"), age_days: 24 },
            SeededLot { asset_code: "ASSET-042", quantity: 2, license_plate: Some("PLT-LR4-0013"), lot_number: Some("LOT-LR4-0276"), serial_number: None, supplier_lot_number: Some("HW-LR4-7742"), age_days: 60 },
            SeededLot { asset_code: "ASSET-043", quantity: 5, license_plate: Some("BIN-ESTP-0019"), lot_number: Some("LOT-ESTP-0334"), serial_number: None, supplier_lot_number: Some("EL-ESTP-9926"), age_days: 44 },
            SeededLot { asset_code: "ASSET-045", quantity: 2, license_plate: Some("PLT-SRV-0004"), lot_number: Some("LOT-SRV-0057"), serial_number: None, supplier_lot_number: Some("EL-SRV-8163"), age_days: 18 },
            SeededLot { asset_code: "ASSET-047", quantity: 1, license_plate: Some("PLT-MZ1-0001"), lot_number: Some("LOT-MZ1-0002"), serial_number: None, supplier_lot_number: Some("EL-MZ1-0003"), age_days: 120 },
            SeededLot { asset_code: "ASSET-050", quantity: 6, license_plate: Some("PLT-FHB-0021"), lot_number: Some("LOT-FHB-0007"), serial_number: None, supplier_lot_number: None, age_days: 14 },
        ];

        /// Quotes a nullable seed string as SQL, or `NULL`.
        fn sql_str(v: Option<&'static str>) -> String {
            match v {
                Some(s) => format!("'{s}'"),
                None => "NULL".to_string(),
            }
        }

        // One statement: a row for every asset, with the stocked counts inlined.
        // Idempotent on re-run via the UNIQUE constraint being *not* violated —
        // ON CONFLICT DO NOTHING keeps a second pass a no-op.
        let cases = STOCKED
            .iter()
            .map(|(code, qty)| format!("WHEN '{code}' THEN {qty}"))
            .collect::<Vec<_>>()
            .join("\n                    ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory (asset_id, quantity, updated_at)
                SELECT id,
                    CASE asset_code
                    {cases}
                    ELSE 0
                    END,
                    NOW()
                FROM assets
                ON CONFLICT (asset_id) DO NOTHING;
                "#,
            ),
        )
        .await?;

        // Lots, resolved by asset code rather than by hardcoded id — the same
        // discipline d015 and d20250602_005 use, so the seed does not depend on
        // what autoincrement happened to hand out.
        let lot_rows = SEEDED_LOTS
            .iter()
            .map(|l| {
                format!(
                    "('{code}', {qty}, {lpn}, {lot}, {ser}, {sup}, NOW() - INTERVAL '{days} days')",
                    code = l.asset_code,
                    qty = l.quantity,
                    lpn = sql_str(l.license_plate),
                    lot = sql_str(l.lot_number),
                    ser = sql_str(l.serial_number),
                    sup = sql_str(l.supplier_lot_number),
                    days = l.age_days,
                )
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory_items (
                    asset_id, quantity, license_plate_number, serial_number,
                    supplier_lot_number, manufacture_date, created_at, updated_at
                )
                SELECT a.id, v.qty, v.lpn, v.ser_no, v.sup_lot, v.mfg_at, v.mfg_at, v.mfg_at
                FROM (VALUES
                    {lot_rows}
                ) AS v(asset_code, qty, lpn, lot_no, ser_no, sup_lot, mfg_at)
                JOIN assets a ON a.asset_code = v.asset_code
                ON CONFLICT DO NOTHING;
                "#,
            ),
        )
        .await?;

        Ok(())
    }

    // ── from d20261213_019_seed_engine_subtree.rs ──
    async fn seed_019_engine_subtree(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// The 19 engine assets this migration inserts (down() deletes exactly these —
        /// an enumerated list, not a code range, so a hand-entered asset can never fall
        /// inside the rollback). ASSET-058 (vehicle) and ASSET-078..086 (first stage)
        /// belong to Task 3 and are deliberately absent.
        const NEW_ASSET_CODES: &str = "'ASSET-059', 'ASSET-060', 'ASSET-061', 'ASSET-062', 'ASSET-063', \
             'ASSET-064', 'ASSET-065', 'ASSET-066', 'ASSET-067', 'ASSET-068', 'ASSET-069', 'ASSET-070', \
             'ASSET-071', 'ASSET-072', 'ASSET-073', 'ASSET-074', 'ASSET-075', 'ASSET-076', 'ASSET-077'";

        /// (code, name, UOM, vendor, unit_cost or NULL, status, description). The four
        /// NULL-cost rows are the engine's unpriced leaves (purchase not finalized).
        const PURCHASED_ASSETS: &[(&str, &str, &str, &str, Option<&str>, &str, &str)] = &[
            ("ASSET-067", "Gimbal Actuator", "EA", "McMaster-Carr", Some("1850.00"), "planned_scheduled", "Thrust-vector control actuator for the engine gimbal"),
            ("ASSET-068", "Main Fuel Valve", "EA", "McMaster-Carr", Some("940.00"), "planned_scheduled", "RP-1 main fuel shutoff valve"),
            ("ASSET-069", "Main Oxidizer Valve", "EA", "McMaster-Carr", Some("980.00"), "planned_scheduled", "LOX main oxidizer shutoff valve"),
            ("ASSET-070", "Ignition System", "EA", "McMaster-Carr", Some("320.00"), "planned_scheduled", "Torch igniter for engine start"),
            ("ASSET-072", "Inconel 718 Alloy Stock", "EA", "McMaster-Carr", None, "planned_scheduled", "Exotic-alloy stock for hot-section parts - purchase not yet finalized"),
            ("ASSET-073", "High-Temp Turbine Bearings", "EA", "McMaster-Carr", None, "planned_scheduled", "Turbopump bearings - purchase not yet finalized"),
            ("ASSET-074", "Seal / Gasket Kit", "EA", "McMaster-Carr", None, "planned_scheduled", "Engine seals and gaskets - purchase not yet finalized"),
            ("ASSET-075", "Plumbing Fittings Assortment", "PK", "McMaster-Carr", Some("76.00"), "kitted_allocated", "Flare and compression fittings for engine plumbing"),
            ("ASSET-076", "Regenerative Cooling Tubing", "FT", "McMaster-Carr", Some("12.40"), "kitted_allocated", "Miniature tubing for regenerative cooling channels"),
            ("ASSET-077", "Turbine Blade Casting", "EA", "McMaster-Carr", None, "planned_scheduled", "Investment-cast turbine blade - purchase not yet finalized"),
        ];

        /// (code, name, status, description) — the nine in-house engine assets.
        /// `unit_cost` stays NULL: a make asset is costed through its BOM.
        const MAKE_ASSETS: &[(&str, &str, &str, &str)] = &[
            ("ASSET-059", "First-Stage Engine", "released_as_prototype", "In-house turbo-pump fuel-injected engine"),
            ("ASSET-060", "Engine Frame / Thrust Structure", "released_to_production", "Structural frame carrying the thrust path"),
            ("ASSET-061", "Combustion Chamber", "released_as_prototype", "Regeneratively cooled combustion chamber"),
            ("ASSET-062", "Nozzle Assembly", "design_under_review", "Contoured nozzle with regenerative cooling"),
            ("ASSET-063", "Turbopump Assembly", "released_as_prototype", "Turbine-driven fuel and oxidizer pump"),
            ("ASSET-064", "Turbine Wheel", "design_under_review", "Turbopump turbine wheel"),
            ("ASSET-065", "Pump Impeller", "design_under_review", "Turbopump impeller"),
            ("ASSET-066", "Injector", "design_under_review", "Fuel-injected injector plate"),
            ("ASSET-071", "Feed Plumbing / Manifold", "design_under_review", "Engine feed lines and manifolds"),
        ];

        /// (subject asset code, BOM description, BOM status) — the BOM name is its
        /// subject asset's name, resolved at insert time.
        const BOM_SEED: &[(&str, &str, &str)] = &[
            ("ASSET-059", "Turbo-pump engine build", "approved"),
            ("ASSET-060", "Frame weldment and thrust structure", "active"),
            ("ASSET-061", "Chamber liner and cooling", "approved"),
            ("ASSET-062", "Nozzle contour and cooling", "draft"),
            ("ASSET-063", "Turbopump assembly", "approved"),
            ("ASSET-064", "Turbine wheel build", "draft"),
            ("ASSET-065", "Impeller build", "draft"),
            ("ASSET-066", "Injector plate and ports", "draft"),
            ("ASSET-071", "Feed plumbing rev A", "draft"),
        ];

        /// (subject asset code, component asset code, qty, UOM, bom_level, notes) — 27
        /// lines. ASSET-022 is a reused d015 leaf (frame fastening), never re-inserted.
        const BOM_ITEMS: &[(&str, &str, i32, &str, &str, &str)] = &[
            // First-Stage Engine
            ("ASSET-059", "ASSET-060", 1, "EA", "sub_assembly", "Thrust structure"),
            ("ASSET-059", "ASSET-061", 1, "EA", "sub_assembly", "Combustion chamber"),
            ("ASSET-059", "ASSET-062", 1, "EA", "sub_assembly", "Nozzle"),
            ("ASSET-059", "ASSET-063", 1, "EA", "sub_assembly", "Turbopump"),
            ("ASSET-059", "ASSET-066", 1, "EA", "sub_assembly", "Injector"),
            ("ASSET-059", "ASSET-067", 1, "EA", "part", "Gimbal actuator"),
            ("ASSET-059", "ASSET-068", 1, "EA", "part", "Main fuel valve"),
            ("ASSET-059", "ASSET-069", 1, "EA", "part", "Main oxidizer valve"),
            ("ASSET-059", "ASSET-070", 1, "EA", "part", "Ignition system"),
            ("ASSET-059", "ASSET-071", 1, "EA", "sub_assembly", "Feed plumbing"),
            // Engine Frame / Thrust Structure
            ("ASSET-060", "ASSET-072", 2, "EA", "part", "Frame alloy stock (unpriced)"),
            ("ASSET-060", "ASSET-022", 4, "PK", "part", "Frame fastening"),
            // Combustion Chamber
            ("ASSET-061", "ASSET-072", 1, "EA", "part", "Chamber liner (unpriced)"),
            ("ASSET-061", "ASSET-076", 20, "FT", "part", "Regen cooling channels"),
            // Nozzle Assembly
            ("ASSET-062", "ASSET-076", 30, "FT", "part", "Nozzle cooling"),
            ("ASSET-062", "ASSET-072", 1, "EA", "part", "Nozzle contour (unpriced)"),
            // Turbopump Assembly
            ("ASSET-063", "ASSET-064", 1, "EA", "sub_assembly", "Turbine wheel"),
            ("ASSET-063", "ASSET-065", 1, "EA", "sub_assembly", "Pump impeller"),
            ("ASSET-063", "ASSET-073", 2, "EA", "part", "Turbopump bearings (unpriced)"),
            // Turbine Wheel
            ("ASSET-064", "ASSET-077", 1, "EA", "part", "Blade casting (unpriced)"),
            ("ASSET-064", "ASSET-072", 1, "EA", "part", "Wheel stock (unpriced)"),
            // Pump Impeller
            ("ASSET-065", "ASSET-072", 1, "EA", "part", "Impeller stock (unpriced)"),
            // Injector
            ("ASSET-066", "ASSET-072", 1, "EA", "part", "Injector plate (unpriced)"),
            ("ASSET-066", "ASSET-075", 8, "PK", "part", "Injector ports"),
            // Feed Plumbing / Manifold
            ("ASSET-071", "ASSET-076", 40, "FT", "part", "Feed lines"),
            ("ASSET-071", "ASSET-075", 12, "PK", "part", "Line fittings"),
            ("ASSET-071", "ASSET-074", 1, "EA", "part", "Seals (unpriced)"),
        ];

        // Timestamps stagger from one shared counter so the relative
        // "Created ... ago" columns show varied labels (same trick as d015).
        let mut ago = 500;

        // ── 1. Purchased assets (engine hardware + exotic-alloy raw stock) ──
        for (code, name, uom, vendor, cost, status, description) in PURCHASED_ASSETS {
            let cost_sql = match cost {
                Some(c) => format!("'{c}'"),
                None => "NULL".to_string(),
            };
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, unit_cost, product_url, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'order_serialization',
                        (SELECT id FROM unit_of_measures WHERE code = '{uom}'), NULL, NULL,
                        '{status}'::asset_status_type,
                        'buy'::procurement_type_enum,
                        COALESCE(
                            (SELECT id FROM vendors WHERE vendor_name = '{vendor}' ORDER BY id LIMIT 1),
                            (SELECT id FROM vendors WHERE approved_vendor = TRUE ORDER BY id LIMIT 1)
                        ),
                        NULL, {cost_sql}, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
            ago -= 1;
        }

        // ── 2. Make assets (the engine tree) ───────────────────────────────
        for (code, name, status, description) in MAKE_ASSETS {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, unit_cost, product_url, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'part_design',
                        (SELECT id FROM unit_of_measures WHERE code = 'EA'), NULL, NULL,
                        '{status}'::asset_status_type,
                        'make'::procurement_type_enum,
                        NULL, NULL, NULL, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
            ago -= 1;
        }

        // ── 2b. Queue the production-ready engine assets for the Work-Orders
        // board (spec 2026-12-19): its sidebar lists Make assets that are
        // `queued_for_production`, but ASSET-059/060 seed as released and
        // would never appear. House rule: fix demo seed data by editing the
        // seed file in place, never a follow-up migration.
        exec_raw_sql(
            manager,
            r#"
            UPDATE assets
            SET status = 'queued_for_production'::asset_status_type,
                category = 'production',
                updated_at = NOW()
            WHERE asset_code IN ('ASSET-059', 'ASSET-060');
            "#,
        )
        .await?;

        // ── 3. One BOM per make asset, named after its subject ────────────────
        for (subject, description, status) in BOM_SEED {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO xboms (asset_id, product_id, version, name, description, effective_date, status, created_by, created_at, updated_at)
                    VALUES (
                        (SELECT id FROM assets WHERE asset_code = '{subject}'), NULL, '1.0',
                        (SELECT name FROM assets WHERE asset_code = '{subject}'),
                        '{description}', NULL, '{status}'::xbom_status_type, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
        }

        // ── 4. BOM line items ───────────────────────────────────────────────
        // sequence_number restarts per subject BOM; no reference designators.
        let mut seq = 0;
        let mut prev_subject = "";
        for (subject, component, qty, uom, level, notes) in BOM_ITEMS {
            seq = if *subject == prev_subject { seq + 1 } else { 1 };
            prev_subject = subject;
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO xbom_items (xbom_id, component_asset_id, quantity, unit_of_measure_id, bom_level, sequence_number, notes, reference_designator_id)
                    VALUES (
                        (SELECT id FROM xboms WHERE asset_id = (SELECT id FROM assets WHERE asset_code = '{subject}')),
                        (SELECT id FROM assets WHERE asset_code = '{component}'),
                        {qty}, (SELECT id FROM unit_of_measures WHERE code = '{uom}'),
                        '{level}'::bom_level_type, {seq}, '{notes}', NULL
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
        }

        // ── 5. Inventory rows — one per asset, all at zero ──────────────────
        // Inventory:Assets is 1:1 (`uq_inventory_asset_id`) and the seed's rule
        // is a stock row for every asset, so each engine asset gets one here.
        // They all read zero: the nine make assets are built to order and the
        // four unpriced leaves can't be received. Task 4 (`d20261213_021`)
        // raises the stocked hardware's counts and plants their lots, so on-hand
        // and lots never disagree at this step.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory (asset_id, quantity, updated_at)
                SELECT id, 0, NOW()
                FROM assets
                WHERE asset_code IN ({codes})
                ON CONFLICT (asset_id) DO NOTHING;
                "#,
                codes = NEW_ASSET_CODES,
            ),
        )
        .await?;

        Ok(())
    }

    // ── from d20261213_020_seed_first_stage_vehicle.rs ──
    async fn seed_020_first_stage_vehicle(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// The 10 assets this migration inserts (down() deletes exactly these — an
        /// enumerated list, not a code range, so a hand-entered asset can never fall
        /// inside the rollback). `ASSET-059..077` (engine) belong to Task 2 / d019.
        const NEW_ASSET_CODES: &str = "'ASSET-058', 'ASSET-078', 'ASSET-079', 'ASSET-080', 'ASSET-081', \
             'ASSET-082', 'ASSET-083', 'ASSET-084', 'ASSET-085', 'ASSET-086'";

        /// (code, name, UOM, vendor, unit_cost, status, description) — the four purchased
        /// first-stage leaves. All are priced (unlike d019's four unpriced engine leaves).
        const PURCHASED_ASSETS: &[(&str, &str, &str, &str, Option<&str>, &str, &str)] = &[
            ("ASSET-083", "2219 Aluminium Alloy Sheet", "EA", "McMaster-Carr", Some("210.00"), "planned_scheduled", "2219 aluminium alloy sheet for tank domes and barrels"),
            ("ASSET-084", "Cryogenic Tank Insulation", "EA", "McMaster-Carr", Some("88.00"), "planned_scheduled", "Cryogenic insulation for the LOX and fuel tanks"),
            ("ASSET-085", "Titanium Grid Fin Stock", "EA", "McMaster-Carr", Some("340.00"), "planned_scheduled", "Titanium stock for the reentry grid fins"),
            ("ASSET-086", "Engine Mount Ring", "EA", "McMaster-Carr", Some("425.00"), "planned_scheduled", "Structural mount ring interfacing the engine to the airframe"),
        ];

        /// (code, name, status, description) — the six in-house make assets: the vehicle
        /// plus the first-stage tree. `unit_cost` stays NULL (costed through the BOM).
        const MAKE_ASSETS: &[(&str, &str, &str, &str)] = &[
            ("ASSET-058", "Rocket", "released_to_production", "Full launch vehicle - first stage plus upper stage"),
            ("ASSET-078", "First-Stage Assembly", "released_as_prototype", "Booster stage carrying the tanks, engine section, and grid fins"),
            ("ASSET-079", "LOX Tank", "released_to_production", "Liquid-oxygen tank for the first stage"),
            ("ASSET-080", "Fuel Tank", "released_to_production", "RP-1 fuel tank for the first stage"),
            ("ASSET-081", "Engine Section", "design_under_review", "Structural section carrying the first-stage engine"),
            ("ASSET-082", "Grid Fin Assembly", "design_draft", "Boost-back steering fin with hinge actuators"),
        ];

        /// (subject asset code, BOM description, BOM status) — the six BOMs. The name is
        /// the subject asset's name, resolved at insert time.
        const BOM_SEED: &[(&str, &str, &str)] = &[
            ("ASSET-058", "Full launch vehicle build", "active"),
            ("ASSET-078", "First-stage assembly build", "active"),
            ("ASSET-079", "LOX tank build", "active"),
            ("ASSET-080", "Fuel tank build", "active"),
            ("ASSET-081", "Engine section build", "draft"),
            ("ASSET-082", "Grid fin assembly build", "draft"),
        ];

        /// (subject asset code, component asset code, qty, UOM, bom_level, notes) — 16
        /// lines. ASSET-024/028 are reused d015 leaves; ASSET-048 (upper stage) and
        /// ASSET-059 (engine) are existing trees claimed by new BOM items, never re-inserted.
        const BOM_ITEMS: &[(&str, &str, i32, &str, &str, &str)] = &[
            // Rocket (vehicle) — claims the first stage and the existing upper stage
            ("ASSET-058", "ASSET-078", 1, "EA", "sub_assembly", "First stage"),
            ("ASSET-058", "ASSET-048", 1, "EA", "sub_assembly", "Upper stage (existing d015 tree)"),
            // First-Stage Assembly
            ("ASSET-078", "ASSET-079", 1, "EA", "sub_assembly", "LOX tank"),
            ("ASSET-078", "ASSET-080", 1, "EA", "sub_assembly", "Fuel tank"),
            ("ASSET-078", "ASSET-081", 1, "EA", "sub_assembly", "Engine section"),
            ("ASSET-078", "ASSET-082", 4, "EA", "sub_assembly", "Boost-back grid fins"),
            ("ASSET-078", "ASSET-024", 24, "EA", "part", "Stage separation nuts (reused d015)"),
            // LOX Tank
            ("ASSET-079", "ASSET-083", 3, "EA", "part", "Tank dome and barrel alloy"),
            ("ASSET-079", "ASSET-084", 1, "EA", "part", "Cryogenic insulation"),
            // Fuel Tank
            ("ASSET-080", "ASSET-083", 3, "EA", "part", "Tank dome and barrel alloy"),
            ("ASSET-080", "ASSET-084", 1, "EA", "part", "Cryogenic insulation"),
            // Engine Section — claims the in-house engine (d019)
            ("ASSET-081", "ASSET-059", 1, "EA", "sub_assembly", "In-house turbo-pump engine"),
            ("ASSET-081", "ASSET-086", 1, "EA", "part", "Engine mount ring"),
            ("ASSET-081", "ASSET-083", 2, "EA", "part", "Mount structure alloy"),
            // Grid Fin Assembly
            ("ASSET-082", "ASSET-085", 2, "EA", "part", "Grid fin titanium stock"),
            ("ASSET-082", "ASSET-028", 2, "EA", "part", "Fin hinge actuators (reused d015)"),
        ];

        // Timestamps stagger from one shared counter so the relative
        // "Created ... ago" columns show varied labels (same trick as d015).
        let mut ago = 500;

        // ── 1. Purchased assets (first-stage hardware) ──────────────────────
        for (code, name, uom, vendor, cost, status, description) in PURCHASED_ASSETS {
            let cost_sql = match cost {
                Some(c) => format!("'{c}'"),
                None => "NULL".to_string(),
            };
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, unit_cost, product_url, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'order_serialization',
                        (SELECT id FROM unit_of_measures WHERE code = '{uom}'), NULL, NULL,
                        '{status}'::asset_status_type,
                        'buy'::procurement_type_enum,
                        COALESCE(
                            (SELECT id FROM vendors WHERE vendor_name = '{vendor}' ORDER BY id LIMIT 1),
                            (SELECT id FROM vendors WHERE approved_vendor = TRUE ORDER BY id LIMIT 1)
                        ),
                        NULL, {cost_sql}, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
            ago -= 1;
        }

        // ── 2. Make assets (vehicle + first-stage tree) ─────────────────────
        for (code, name, status, description) in MAKE_ASSETS {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO assets (
                        asset_code, name, product_id, description, category,
                        unit_of_measure_id, weight, dimensions, status,
                        procurement_type, vendor_id, version_id, unit_cost, product_url, created_at, updated_at
                    ) VALUES (
                        '{code}', '{name}', NULL, '{description}', 'part_design',
                        (SELECT id FROM unit_of_measures WHERE code = 'EA'), NULL, NULL,
                        '{status}'::asset_status_type,
                        'make'::procurement_type_enum,
                        NULL, NULL, NULL, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
            ago -= 1;
        }

        // ── 2b. Queue the vehicle for the Work-Orders board (spec
        // 2026-12-19): ASSET-058 seeds as released_to_production and would
        // never appear in the sidebar's `queued_for_production` filter.
        // House rule: fix demo seed data in place, never a follow-up migration.
        exec_raw_sql(
            manager,
            r#"
            UPDATE assets
            SET status = 'queued_for_production'::asset_status_type,
                category = 'production',
                updated_at = NOW()
            WHERE asset_code = 'ASSET-058';
            "#,
        )
        .await?;

        // ── 3. One BOM per make asset, named after its subject ────────────────
        for (subject, description, status) in BOM_SEED {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO xboms (asset_id, product_id, version, name, description, effective_date, status, created_by, created_at, updated_at)
                    VALUES (
                        (SELECT id FROM assets WHERE asset_code = '{subject}'), NULL, '1.0',
                        (SELECT name FROM assets WHERE asset_code = '{subject}'),
                        '{description}', NULL, '{status}'::xbom_status_type, NULL,
                        NOW() - INTERVAL '{ago} minutes', NOW() - INTERVAL '{ago} minutes'
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
        }

        // ── 4. BOM line items ───────────────────────────────────────────────
        // sequence_number restarts per subject BOM; no reference designators.
        // Reused leaves (ASSET-024/028) and the claimed existing trees
        // (ASSET-048 upper stage, ASSET-059 engine) appear as components and
        // are resolved by code, never re-inserted.
        let mut seq = 0;
        let mut prev_subject = "";
        for (subject, component, qty, uom, level, notes) in BOM_ITEMS {
            seq = if *subject == prev_subject { seq + 1 } else { 1 };
            prev_subject = subject;
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    INSERT INTO xbom_items (xbom_id, component_asset_id, quantity, unit_of_measure_id, bom_level, sequence_number, notes, reference_designator_id)
                    VALUES (
                        (SELECT id FROM xboms WHERE asset_id = (SELECT id FROM assets WHERE asset_code = '{subject}')),
                        (SELECT id FROM assets WHERE asset_code = '{component}'),
                        {qty}, (SELECT id FROM unit_of_measures WHERE code = '{uom}'),
                        '{level}'::bom_level_type, {seq}, '{notes}', NULL
                    )
                    ON CONFLICT DO NOTHING;
                    "#,
                ),
            )
            .await?;
        }

        // ── 5. Inventory rows — one per asset, all at zero ──────────────────
        // Same rule as d019: Inventory:Assets is 1:1, so every asset gets a row.
        // All read zero here — the six make assets are built to order; Task 4
        // (`d20261213_021`) raises the four stocked first-stage leaves and plants
        // their lots, so on-hand and lots never disagree at this step.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory (asset_id, quantity, updated_at)
                SELECT id, 0, NOW()
                FROM assets
                WHERE asset_code IN ({codes})
                ON CONFLICT (asset_id) DO NOTHING;
                "#,
                codes = NEW_ASSET_CODES,
            ),
        )
        .await?;

        Ok(())
    }

    // ── from d20261213_021_seed_inventory_alignment.rs ──
    async fn seed_021_inventory_alignment(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// (asset code, on-hand) — the counts this migration raises. The ten new leaves
        /// were planted at zero by d019/d020; the three shared assets carry d017's
        /// upper-stage-only counts until now.
        const STOCKED: &[(&str, i32)] = &[
            // Engine hardware (new stocked leaves).
            ("ASSET-067", 1),   // Gimbal Actuator — big-ticket one-off
            ("ASSET-068", 1),   // Main Fuel Valve — big-ticket one-off
            ("ASSET-069", 1),   // Main Oxidizer Valve — big-ticket one-off
            ("ASSET-070", 1),   // Ignition System — big-ticket one-off
            ("ASSET-075", 24),  // Plumbing Fittings — 20 PK needed, +margin
            ("ASSET-076", 110), // Regen Cooling Tubing — 90 FT needed, +margin
            // First-stage hardware (new stocked leaves).
            ("ASSET-083", 10),  // 2219 Aluminium Sheet — 8 needed, +margin
            ("ASSET-084", 2),   // Cryogenic Insulation — 2 needed, per-tank exact
            ("ASSET-085", 10),  // Titanium Grid Fin Stock — 8 needed, +margin
            ("ASSET-086", 1),   // Engine Mount Ring — big-ticket one-off
            // Shared d015 assets that grow for the first-stage/engine draw.
            ("ASSET-022", 64),  // Hex Bolt M6 — 60 + 4 (engine frame)
            ("ASSET-024", 72),  // Stage Separation Nut — 48 + 24 (first stage)
            ("ASSET-028", 10),  // Servo Motor SM-220 — 2 + 8 (grid-fin hinges)
        ];


        /// One lot this migration plants. Mirrors d017's `SeededLot`, minus the optional
        /// `serial_number` (none of these are serial-tracked — only d015's ASSET-030 is)
        /// — every lot here is received stock, so `supplier_lot_number` is always set.
        struct SeededLot {
            asset_code: &'static str,
            quantity: i32,
            license_plate: &'static str,
            lot_number: &'static str,
            supplier_lot_number: &'static str,
            age_days: i32,
        }

        /// The thirteen lots: ten new (one per new stocked leaf) + three companion
        /// second-receipts for the grown shared assets, so each shared asset's lots still
        /// sum to its raised on-hand. Lot numbers / plates / supplier batches per the
        /// spec §Lots; the companion batches continue d017's `LOT-<abbrev>-<num>` scheme.
        const NEW_LOTS: &[SeededLot] = &[
            // ── Ten new lots (engine + first-stage hardware) ──
            SeededLot { asset_code: "ASSET-067", quantity: 1,   license_plate: "PLT-GMB-0031",  lot_number: "LOT-GMB-0811",  supplier_lot_number: "HW-GMB-1201", age_days: 12 },
            SeededLot { asset_code: "ASSET-068", quantity: 1,   license_plate: "PLT-FVX-0032",  lot_number: "LOT-FVX-0812",  supplier_lot_number: "HW-FVX-1202", age_days: 11 },
            SeededLot { asset_code: "ASSET-069", quantity: 1,   license_plate: "PLT-OVX-0033",  lot_number: "LOT-OVX-0813",  supplier_lot_number: "HW-OVX-1203", age_days: 11 },
            SeededLot { asset_code: "ASSET-070", quantity: 1,   license_plate: "PLT-IGN-0034",  lot_number: "LOT-IGN-0814",  supplier_lot_number: "HW-IGN-1204", age_days: 10 },
            SeededLot { asset_code: "ASSET-075", quantity: 24,  license_plate: "BIN-FIT-0039",  lot_number: "LOT-FIT-0819",  supplier_lot_number: "HW-FIT-1206", age_days: 15 },
            SeededLot { asset_code: "ASSET-076", quantity: 110, license_plate: "REEL-COO-0040", lot_number: "LOT-COO-0820",  supplier_lot_number: "RM-COO-3304", age_days: 14 },
            SeededLot { asset_code: "ASSET-083", quantity: 10,  license_plate: "PLT-2219-0035", lot_number: "LOT-2219-0815", supplier_lot_number: "RM-2219-3301", age_days: 18 },
            SeededLot { asset_code: "ASSET-084", quantity: 2,   license_plate: "PLT-INS-0036",  lot_number: "LOT-INS-0816",  supplier_lot_number: "RM-INS-3302", age_days: 17 },
            SeededLot { asset_code: "ASSET-085", quantity: 10,  license_plate: "PLT-TIG-0037",  lot_number: "LOT-TIG-0817",  supplier_lot_number: "RM-TIG-3303", age_days: 17 },
            SeededLot { asset_code: "ASSET-086", quantity: 1,   license_plate: "PLT-EMR-0038",  lot_number: "LOT-EMR-0818",  supplier_lot_number: "HW-EMR-1205", age_days: 16 },
            // ── Three companion lots (a second receipt for each grown shared asset) ──
            SeededLot { asset_code: "ASSET-022", quantity: 4,  license_plate: "BIN-M6-0129",   lot_number: "LOT-M6-1290",   supplier_lot_number: "HW-M6-6612", age_days: 8 },
            SeededLot { asset_code: "ASSET-024", quantity: 24, license_plate: "BIN-SSN-0044",  lot_number: "LOT-SSN-0922",  supplier_lot_number: "HW-SSN-5513", age_days: 7 },
            SeededLot { asset_code: "ASSET-028", quantity: 8,  license_plate: "PLT-SM2-0044",  lot_number: "LOT-SM2-0234",  supplier_lot_number: "EL-SM2-7715", age_days: 7 },
        ];

        // ── 1. Raise the on-hand counts (resolve by code, never by id) ──────
        for (code, qty) in STOCKED {
            exec_raw_sql(
                manager,
                &format!(
                    "UPDATE inventory SET quantity = {qty}, updated_at = NOW() \
                     WHERE asset_id = (SELECT id FROM assets WHERE asset_code = '{code}');"
                ),
            )
            .await?;
        }

        // ── 2. Plant the lots, resolved by asset code (d017's discipline) ────
        let lot_rows = NEW_LOTS
            .iter()
            .map(|l| {
                format!(
                    "('{code}', {qty}, '{lpn}', '{lot}', '{sup}', NOW() - INTERVAL '{days} days')",
                    code = l.asset_code,
                    qty = l.quantity,
                    lpn = l.license_plate,
                    lot = l.lot_number,
                    sup = l.supplier_lot_number,
                    days = l.age_days,
                )
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory_items (
                    asset_id, quantity, license_plate_number, serial_number,
                    supplier_lot_number, manufacture_date, created_at, updated_at
                )
                SELECT a.id, v.qty, v.lpn, NULL, v.sup_lot, v.mfg_at, v.mfg_at, v.mfg_at
                FROM (VALUES
                    {lot_rows}
                ) AS v(asset_code, qty, lpn, lot_no, sup_lot, mfg_at)
                JOIN assets a ON a.asset_code = v.asset_code
                ON CONFLICT DO NOTHING;
                "#,
            ),
        )
        .await?;

        Ok(())
    }

    // ── from d20261213_022_seed_cages.rs ──
    async fn seed_022_cages(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// `(code, name)` — five cages, grouped so everything in a cage belongs
        /// together: A1 takes all structural stock (fasteners, sheet, bar), A2 the
        /// ESD-controlled electronics, B1 the in-house engine's hardware plus the
        /// big-ticket buys, C1 the compute and panel gear, D1 the machines that are not
        /// standing at a station.
        const CAGES: &[(&str, &str)] = &[
            ("CAGE-A1", "Structures — fasteners, sheet & bar stock"),
            ("CAGE-A2", "Avionics & electro-mechanical — ESD-controlled"),
            ("CAGE-B1", "Engine hardware & heavy structures"),
            ("CAGE-C1", "Compute, networking & panel control"),
            ("CAGE-D1", "Equipment staging — unplaced machines & tools"),
        ];

        /// `(cage code, bin number)` — the thirteen bins. Each holds several part
        /// numbers; the trailing comment lists the assets that land in it, which is
        /// exactly what `d20261214_025`'s `BIN_MAP` mirrors (35 assets across the 12
        /// stock bins — LOT-EQP-01 is not in that map, it holds machines, not ledger
        /// rows). Grouped by cage: A1 ×4, A2 ×3, B1 ×3, C1 ×2, D1 ×1.
        const CAGE_LOTS: &[(&str, &str)] = &[
            // ── CAGE-A1 — structures: fasteners, sheet & bar stock ──
            ("CAGE-A1", "LOT-FAST-01"),  // 022 Hex Bolt M6 · 023 Counterscrew M4 · 024 Stage Separation Nut · 026 Fairing Hinge Pin
            ("CAGE-A1", "LOT-FAST-02"),  // 025 Linear Bushing 8mm · 027 Titanium Fastener Kit
            ("CAGE-A1", "LOT-SHEET-01"), // 019 2024-T6 sheet · 021 304 Stainless Sheet · 083 2219 aluminium
            ("CAGE-A1", "LOT-BAR-01"),   // 020 6061 Aluminium Block · 085 Ti Grid Fin Stock · 084 Cryogenic Insulation

            // ── CAGE-A2 — avionics & electro-mechanical, ESD-controlled ──
            ("CAGE-A2", "LOT-ESD-01"),   // 030 STM32H7 boards ×3 · 037 Nucleo Board · 038 PCBA Bare Board
            ("CAGE-A2", "LOT-ESD-02"),   // 031 Proximity Sensor PZ-88 · 034 D-Sub Connector Pack · 035 Shielded Wire 22AWG
            ("CAGE-A2", "LOT-MECH-01"),  // 028 Servo Motor SM-220 · 032 Ruggedized Avionics Enclosure

            // ── CAGE-B1 — engine hardware & heavy structures ──
            ("CAGE-B1", "LOT-ENG-01"),   // 067 Gimbal Actuator · 068 Main Fuel Valve · 069 Main Oxidizer Valve · 070 Ignition System
            ("CAGE-B1", "LOT-ENG-02"),   // 086 Engine Mount Ring · 075 Plumbing Fittings · 076 Regen Cooling Tubing
            ("CAGE-B1", "LOT-HVY-01"),   // 047 Mainframe Z1 · 042 Linear Rail Set LR-450 · 050 Fairing Hinge Bracket (the make item)

            // ── CAGE-C1 — compute, networking & panel control ──
            ("CAGE-C1", "LOT-IT-01"),    // 045 Rack Server 2U · 039 24-Port Network Switch
            ("CAGE-C1", "LOT-PANEL-01"), // 040 Industrial Floor PC (HMI) · 041 Industrial PLC · 043 E-Stop Button Module

            // ── CAGE-D1 — staging: what is not standing at a station ──
            // Equipment/tool *instances*, binned by `equipment.inventory_lot_id` /
            // `tools.inventory_lot_id` (m20261224_042). No `inventory_items` row points
            // here: d041's six unplaced spares do.
            ("CAGE-D1", "LOT-EQP-01"),   // d041's unplaced spares — 087 · 088 · 089 · 094 · 100 · 116
        ];

        fn cage_values() -> String {
            CAGES
                .iter()
                .map(|(code, name)| format!("('{}', '{}')", code, name))
                .collect::<Vec<_>>()
                .join(", ")
        }

        fn lot_values() -> String {
            CAGE_LOTS
                .iter()
                .map(|(code, lot)| format!("('{}', '{}')", code, lot))
                .collect::<Vec<_>>()
                .join(", ")
        }

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO cages (code, name)
                VALUES {cages}
                ON CONFLICT (code) DO NOTHING;

                INSERT INTO inventory_lots (cage_id, lot_number, created_at, updated_at)
                SELECT c.id, v.lot_number, NOW(), NOW()
                FROM (VALUES {lots}) AS v(cage_code, lot_number)
                JOIN cages c ON c.code = v.cage_code
                ON CONFLICT (cage_id, lot_number) DO NOTHING;
                "#,
                cages = cage_values(),
                lots = lot_values(),
            ),
        )
        .await?;

        Ok(())
    }

    // ── from d20261214_025_seed_lot_assignments.rs ──
    async fn seed_025_lot_assignments(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// `(asset code, bin number)` — every stocked asset lands in one bin, matching
        /// `d20261213_022`'s `CAGE_LOTS` one-for-one (35 assets, 12 bins). Keyed by
        /// asset rather than by the item's lot number because a bin holds several part
        /// numbers; the seeded-floor test asserts the two stay in sync.
        const BIN_MAP: &[(&str, &str)] = &[
            // ── CAGE-A1 — structures: fasteners, sheet & bar stock ──
            ("ASSET-019", "LOT-SHEET-01"), // 2024-T6 sheet (×2 receipts)
            ("ASSET-021", "LOT-SHEET-01"), // 304 Stainless Sheet
            ("ASSET-083", "LOT-SHEET-01"), // 2219 aluminium — tank dome & barrel
            ("ASSET-020", "LOT-BAR-01"),   // 6061 Aluminium Block
            ("ASSET-084", "LOT-BAR-01"),   // Cryogenic Insulation
            ("ASSET-085", "LOT-BAR-01"),   // Titanium Grid Fin Stock
            ("ASSET-022", "LOT-FAST-01"),  // Hex Bolt M6 (×2 receipts)
            ("ASSET-023", "LOT-FAST-01"),  // Counterscrew M4
            ("ASSET-024", "LOT-FAST-01"),  // Stage Separation Nut (×2 receipts)
            ("ASSET-026", "LOT-FAST-01"),  // Fairing Hinge Pin
            ("ASSET-025", "LOT-FAST-02"),  // Linear Bushing 8mm
            ("ASSET-027", "LOT-FAST-02"),  // Titanium Fastener Kit

            // ── CAGE-A2 — avionics & electro-mechanical, ESD-controlled ──
            ("ASSET-030", "LOT-ESD-01"),   // STM32H7 boards (×3 serialized units)
            ("ASSET-037", "LOT-ESD-01"),   // STM32H7 Nucleo Board
            ("ASSET-038", "LOT-ESD-01"),   // STM32F4 PCBA Bare Board
            ("ASSET-031", "LOT-ESD-02"),   // Proximity Sensor PZ-88
            ("ASSET-034", "LOT-ESD-02"),   // D-Sub Connector Pack
            ("ASSET-035", "LOT-ESD-02"),   // Shielded Wire 22AWG
            ("ASSET-028", "LOT-MECH-01"),  // Servo Motor SM-220 (×2 receipts)
            ("ASSET-032", "LOT-MECH-01"),  // Ruggedized Avionics Enclosure

            // ── CAGE-B1 — engine hardware & heavy structures ──
            ("ASSET-067", "LOT-ENG-01"),   // Gimbal Actuator
            ("ASSET-068", "LOT-ENG-01"),   // Main Fuel Valve
            ("ASSET-069", "LOT-ENG-01"),   // Main Oxidizer Valve
            ("ASSET-070", "LOT-ENG-01"),   // Ignition System
            ("ASSET-075", "LOT-ENG-02"),   // Plumbing Fittings
            ("ASSET-076", "LOT-ENG-02"),   // Regen Cooling Tubing
            ("ASSET-086", "LOT-ENG-02"),   // Engine Mount Ring
            ("ASSET-042", "LOT-HVY-01"),   // Linear Rail Set LR-450
            ("ASSET-047", "LOT-HVY-01"),   // Mainframe Z1
            ("ASSET-050", "LOT-HVY-01"),   // Fairing Hinge Bracket — the make item

            // ── CAGE-C1 — compute, networking & panel control ──
            ("ASSET-039", "LOT-IT-01"),    // 24-Port Network Switch
            ("ASSET-045", "LOT-IT-01"),    // Rack Server 2U
            ("ASSET-040", "LOT-PANEL-01"), // Industrial Floor PC (HMI)
            ("ASSET-041", "LOT-PANEL-01"), // Industrial PLC Controller
            ("ASSET-043", "LOT-PANEL-01"), // E-Stop Button Module
        ];

        /// The `BIN_MAP` rows as a SQL `VALUES` list, aliased `(asset_code, lot_number)`.
        fn bin_map_values() -> String {
            BIN_MAP
                .iter()
                .map(|(asset, lot)| format!("('{}', '{}')", asset, lot))
                .collect::<Vec<_>>()
                .join(", ")
        }

        exec_raw_sql(
            manager,
            &format!(
                r#"
                UPDATE inventory_items ii
                SET inventory_lot_id = sub.lot_id
                FROM (
                    SELECT item.id AS item_id, MIN(lot.id) AS lot_id
                    FROM inventory_items item
                    JOIN assets a ON a.id = item.asset_id
                    JOIN (VALUES {map}) AS m(asset_code, lot_number)
                      ON m.asset_code = a.asset_code
                    JOIN inventory_lots lot ON lot.lot_number = m.lot_number
                    GROUP BY item.id
                ) sub
                WHERE ii.id = sub.item_id;
                "#,
                map = bin_map_values(),
            ),
        )
        .await?;
        Ok(())
    }

    // ── from d20261215_027_seed_cad_drawings.rs ──
    async fn seed_027_cad_drawings(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        use std::path::{Path, PathBuf};

        /// Where the STEP catalog lives: `CAD_DIR` if set, else this crate's
        /// `src/migration/cad` (the manifest dir is backend/).
        fn cad_dir() -> PathBuf {
            if let Ok(dir) = std::env::var("CAD_DIR") {
                return PathBuf::from(dir);
            }
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/migration/cad")
        }

        /// `(asset code, filename, bytes)` per `.step` in the CAD folder, sorted.
        fn step_files(dir: &Path) -> Vec<(String, String, Vec<u8>)> {
            let entries = std::fs::read_dir(dir).unwrap_or_else(|e| {
                panic!("CAD drawings folder {} unreadable: {e} — set CAD_DIR", dir.display())
            });
            let mut out: Vec<(String, String, Vec<u8>)> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "step"))
                .map(|p| {
                    let fname = p.file_name().unwrap().to_string_lossy().into_owned();
                    let code = fname.split('_').next().unwrap().to_string();
                    let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("reading {}: {e}", p.display()));
                    (code, fname, bytes)
                })
                .collect();
            out.sort();
            out
        }

        /// Lowercase hex — the only safe way to put binary in an unprepared SQL string.
        fn hex(bytes: &[u8]) -> String {
            let mut s = String::with_capacity(bytes.len() * 2);
            for b in bytes {
                s.push_str(&format!("{b:02x}"));
            }
            s
        }

        let files = step_files(&cad_dir());
        if files.is_empty() {
            panic!("no .step files found in {}", cad_dir().display());
        }
        let sql: String = files
            .iter()
            .map(|(code, fname, bytes)| {
                format!(
                    "UPDATE assets SET cad_drawing = decode('{h}', 'hex'), \
                     cad_drawing_filename = '{f}' WHERE asset_code = '{c}';",
                    h = hex(bytes),
                    f = fname,
                    c = code
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        exec_raw_sql(manager, &sql).await
    }

    // ── from d20261217_029_seed_equipment_assets.rs ──
    async fn seed_029_equipment_assets(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// (code, name, vendor, unit_cost) — the §5.1 table, transcribed exactly.
        const EQUIPMENT_ASSETS: &[(&str, &str, &str, &str)] = &[
            ("ASSET-087", "CNC Vertical Milling Center", "Atlas Industrial", "145000.00"),
            ("ASSET-088", "CNC Turning Center", "Atlas Industrial", "168000.00"),
            ("ASSET-089", "Manual Knee Mill", "Atlas Industrial", "22500.00"),
            ("ASSET-090", "Coordinate Measuring Machine", "Atlas Industrial", "96000.00"),
            ("ASSET-091", "Surface Plate & Inspection Set", "McMaster-Carr", "3800.00"),
            ("ASSET-092", "Parts Wash Station", "McMaster-Carr", "5200.00"),
            ("ASSET-093", "Bench Grinder (Deburr)", "McMaster-Carr", "1450.00"),
            ("ASSET-094", "TIG Welder 250A", "McMaster-Carr", "8500.00"),
            ("ASSET-095", "MIG Welder 350A", "McMaster-Carr", "6900.00"),
            ("ASSET-096", "Welding Positioner", "Atlas Industrial", "18400.00"),
            ("ASSET-097", "Fume Extraction Unit", "McMaster-Carr", "4300.00"),
            ("ASSET-098", "Belt Sander / Finish Grinder", "McMaster-Carr", "3600.00"),
            ("ASSET-099", "Weld Fixture Table", "Atlas Industrial", "7800.00"),
            ("ASSET-100", "Autoclave Cure Vessel", "Atlas Industrial", "210000.00"),
            ("ASSET-101", "Vacuum Infusion Pump Set", "McMaster-Carr", "12500.00"),
            ("ASSET-102", "Cure Oven", "Atlas Industrial", "38000.00"),
            ("ASSET-103", "Trim Router Bench", "McMaster-Carr", "5600.00"),
            ("ASSET-104", "Vacuum Bagging Kit", "McMaster-Carr", "2800.00"),
            ("ASSET-105", "5t Hoist Crane", "Atlas Industrial", "32000.00"),
            ("ASSET-106", "Digital Torque Wrench Set", "McMaster-Carr", "4700.00"),
            ("ASSET-107", "Hydraulic Jack Set 20t", "Atlas Industrial", "11500.00"),
            ("ASSET-108", "Engine Assembly Rotating Stand", "Atlas Industrial", "26500.00"),
            ("ASSET-109", "Clean Bench Workcell", "McMaster-Carr", "8800.00"),
            ("ASSET-110", "Thrust Structure Test Jig", "Atlas Industrial", "15300.00"),
            ("ASSET-111", "Gimbal Actuator Test Set", "Atlas Industrial", "19800.00"),
            ("ASSET-112", "DAQ Acquisition System", "McMaster-Carr", "24000.00"),
            ("ASSET-113", "Ultrasonic NDT Flaw Detector", "McMaster-Carr", "17600.00"),
            ("ASSET-114", "Avionics Tester", "McMaster-Carr", "21500.00"),
            ("ASSET-115", "Load Cell Test Rig 5k lbf", "Atlas Industrial", "34000.00"),
            ("ASSET-116", "Environmental Test Chamber", "Atlas Industrial", "88000.00"),
            ("ASSET-117", "Precision Bench Scale", "McMaster-Carr", "6400.00"),
        ];

        // ── 1. The 31 equipment assets ─────────────────────────────────────
        // asset_code has no unique constraint, so idempotency is a WHERE NOT
        // EXISTS rather than ON CONFLICT.
        let asset_rows = EQUIPMENT_ASSETS
            .iter()
            .map(|(code, name, vendor, cost)| {
                format!("('{}', '{}', '{}', {})", code, name, vendor, cost)
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO assets (
                    asset_code, name, product_id, description, category,
                    is_equipment, unit_of_measure_id, weight, dimensions, status,
                    procurement_type, vendor_id, version_id, unit_cost, created_at, updated_at
                )
                SELECT
                    v.code, v.name, NULL, NULL, 'production',
                    TRUE, (SELECT id FROM unit_of_measures WHERE code = 'EA'), NULL, NULL,
                    'completed'::asset_status_type,
                    'buy'::procurement_type_enum,
                    COALESCE(
                        (SELECT id FROM vendors WHERE vendor_name = v.vendor ORDER BY id LIMIT 1),
                        (SELECT id FROM vendors WHERE approved_vendor = TRUE ORDER BY id LIMIT 1)
                    ),
                    NULL, v.cost::NUMERIC(20,10), NOW(), NOW()
                FROM (VALUES
                    {asset_rows}
                ) AS v(code, name, vendor, cost)
                WHERE NOT EXISTS (
                    SELECT 1 FROM assets a WHERE a.asset_code = v.code
                );
                "#,
            ),
        )
        .await?;

        // ── 2. One inventory aggregate row per asset (qty 1, allocated 1) ──
        // d041 installs one machine per asset at a work-center station, so the
        // unit is committed to that station rather than free to promise.
        let codes = EQUIPMENT_ASSETS
            .iter()
            .map(|(code, ..)| format!("'{code}'"))
            .collect::<Vec<_>>()
            .join(", ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory (asset_id, quantity, quantity_allocated, updated_at)
                SELECT a.id, 1, 1, NOW()
                FROM assets a
                WHERE a.asset_code IN ({codes})
                ON CONFLICT (asset_id) DO NOTHING;
                "#,
            ),
        )
        .await?;

        // ── 3. One ledger row per asset: serial + vendor batch, no lot ──────
        // Serials are EQP-<digits>-S1; the partial unique index on serial is the
        // re-run guard (belt-and-braces with the WHERE NOT EXISTS below). Vendor
        // batches run sequentially per vendor: ATL-EQP-22xx / MC-EQP-33xx.
        let mut atl = 2200;
        let mut mc = 3300;
        let ledger_rows = EQUIPMENT_ASSETS
            .iter()
            .enumerate()
            .map(|(i, (code, _, vendor, _))| {
                let digits = &code[6..]; // "ASSET-087" -> "087"
                let serial = format!("EQP-{digits}-S1");
                let sup_lot = if vendor.starts_with("Atlas") {
                    atl += 1;
                    format!("ATL-EQP-{atl}")
                } else {
                    mc += 1;
                    format!("MC-EQP-{mc}")
                };
                let days = 30 + (i as i32) * 7; // staggered ages
                format!("('{}', '{}', '{}', {days})", code, serial, sup_lot)
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory_items (
                    asset_id, quantity, quantity_allocated, serial_number,
                    supplier_lot_number, manufacture_date, created_at, updated_at
                )
                SELECT
                    a.id, 1, 1, v.serial, v.sup_lot,
                    NOW() - (v.days * INTERVAL '1 day'), NOW(), NOW()
                FROM (VALUES
                    {ledger_rows}
                ) AS v(asset_code, serial, sup_lot, days)
                JOIN assets a ON a.asset_code = v.asset_code
                WHERE NOT EXISTS (
                    SELECT 1 FROM inventory_items ii WHERE ii.serial_number = v.serial
                )
                ON CONFLICT DO NOTHING;
                "#,
            ),
        )
        .await?;

        Ok(())
    }

    // ── from d20261217_030_seed_work_centers.rs ──
    async fn seed_030_work_centers(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// (code, name, description, location, capacity, shape ring `[[x,y],…]`) — the
        /// §5.2 centers. Descriptions are one line each; WC-MACH's is the spec's example,
        /// the rest follow. The ring literals are wrapped in closed GeoJSON for
        /// `ST_GeomFromGeoJSON` — the column is `work_centers.shape geometry(Polygon, 0)`
        /// (round 4; renamed from `polygon` in round 4.5).
        const CENTERS: &[(&str, &str, &str, &str, i32, &str)] = &[
            (
                "WC-MACH",
                "Machining & Structures",
                "CNC milling, turning, CMM inspection and deburr for structural parts",
                "Building 1 — South Shop",
                10,
                "[[0,0],[1000,0],[1000,350],[450,350],[450,700],[0,700]]",
            ),
            (
                "WC-WELD",
                "Welding & Metal Fab",
                "TIG and MIG welding, fixture work, and grind/blend for metal structures",
                "Building 1 — North Shop",
                8,
                "[[0,0],[900,0],[900,550],[0,550]]",
            ),
            (
                "WC-COMP",
                "Composite Layup & Cure",
                "Composite layup, vacuum infusion and autoclave cure for stringers and skins",
                "Building 2 — East Wing",
                6,
                "[[0,0],[250,0],[250,400],[650,400],[650,0],[900,0],[900,700],[0,700]]",
            ),
            (
                "WC-ASSY",
                "Engine & Stage Assembly",
                "Engine, thrust-structure and stage assembly in the clean bay",
                "Building 2 — Clean Bay",
                12,
                "[[0,0],[1000,0],[1000,300],[650,300],[650,750],[350,750],[350,300],[0,300]]",
            ),
            (
                "WC-TEST",
                "Test & QA",
                "Engine, structural and environmental test plus NDT and weigh-station QA",
                "Building 3 — Test Cell",
                9,
                "[[200,0],[600,0],[800,350],[600,700],[200,700],[0,350]]",
            ),
        ];

        /// (center_code, code, name, kind, x, y, width, height) — the §5.2 stations,
        /// seeded as rectangular footprint rings into `work_stations.shape` (round 4.5:
        /// stations are polygons, not pos/size columns). Round-3 fix (2026-12-18):
        /// regridded into aligned rows per center with ≥40px wall margins and clear of
        /// the polygon notches (screenshot: stations sat on corners and walls).
        /// Round-4.5 fix: WC-WELD rows tightened to 160px tall (y 40 / 320) — the old
        /// 170px rows left no 160×100 free spot anywhere on the floor.
        const STATIONS: &[(&str, &str, &str, &str, i32, i32, i32, i32)] = &[
            ("WC-MACH", "WS-MACH-01", "CNC Mill Bay", "machine", 40, 40, 200, 150),
            ("WC-MACH", "WS-MACH-02", "CNC Lathe Bay", "machine", 280, 40, 200, 150),
            ("WC-MACH", "WS-MACH-03", "Manual Mill Station", "machine", 520, 40, 200, 150),
            ("WC-MACH", "WS-MACH-04", "Deburr & Wash Bench", "bench", 760, 40, 200, 150),
            ("WC-MACH", "WS-MACH-05", "CMM Inspection Desk", "desk", 40, 430, 160, 150),
            ("WC-MACH", "WS-MACH-06", "Stock Staging", "table", 240, 430, 160, 150),
            ("WC-WELD", "WS-WELD-01", "Weld Cell 1", "machine", 40, 40, 240, 160),
            ("WC-WELD", "WS-WELD-02", "Weld Cell 2", "machine", 330, 40, 240, 160),
            ("WC-WELD", "WS-WELD-03", "Weld Table", "table", 620, 40, 240, 160),
            ("WC-WELD", "WS-WELD-04", "Fixture Bench", "bench", 40, 320, 240, 160),
            ("WC-WELD", "WS-WELD-05", "Grinding Bay", "bench", 330, 320, 240, 160),
            ("WC-WELD", "WS-WELD-06", "Fume Hood Station", "hood", 620, 320, 240, 160),
            ("WC-COMP", "WS-COMP-01", "Layup Table 1", "table", 40, 60, 170, 170),
            ("WC-COMP", "WS-COMP-02", "Layup Table 2", "table", 40, 300, 170, 170),
            ("WC-COMP", "WS-COMP-03", "Vacuum Infusion Bench", "bench", 690, 60, 170, 170),
            ("WC-COMP", "WS-COMP-04", "Autoclave Area", "machine", 690, 300, 170, 170),
            ("WC-COMP", "WS-COMP-05", "Cure Oven", "machine", 290, 470, 140, 160),
            ("WC-COMP", "WS-COMP-06", "Trim Bay", "bench", 470, 470, 140, 160),
            ("WC-ASSY", "WS-ASSY-01", "Engine Assembly Stand", "stand", 40, 60, 200, 170),
            ("WC-ASSY", "WS-ASSY-02", "Thrust Structure Jig", "stand", 280, 60, 200, 170),
            ("WC-ASSY", "WS-ASSY-03", "Gimbal Test Position", "stand", 520, 60, 200, 170),
            ("WC-ASSY", "WS-ASSY-04", "Torque Station", "bench", 760, 60, 200, 170),
            ("WC-ASSY", "WS-ASSY-05", "Hoist/Crane Bay", "machine", 390, 345, 220, 100),
            ("WC-ASSY", "WS-ASSY-06", "Clean Bench", "bench", 390, 475, 220, 100),
            ("WC-ASSY", "WS-ASSY-07", "Stage Mate Table", "table", 390, 605, 220, 100),
            ("WC-TEST", "WS-TEST-01", "Engine Test Stand 1", "stand", 180, 60, 200, 120),
            ("WC-TEST", "WS-TEST-02", "Engine Test Stand 2", "stand", 420, 60, 200, 120),
            ("WC-TEST", "WS-TEST-03", "Structural Test Rig", "stand", 60, 260, 200, 120),
            ("WC-TEST", "WS-TEST-04", "NDT Bench", "bench", 300, 260, 200, 120),
            ("WC-TEST", "WS-TEST-05", "Avionics Test Bench", "bench", 540, 260, 200, 120),
            ("WC-TEST", "WS-TEST-06", "Weigh Station", "desk", 180, 460, 200, 120),
            ("WC-TEST", "WS-TEST-07", "Environmental Soak Bay", "machine", 420, 460, 200, 120),
        ];

        // ── 1. Centers ─────────────────────────────────────────────────────
        let center_rows = CENTERS
            .iter()
            .map(|(code, name, desc, loc, cap, poly)| {
                let ring: Vec<[i32; 2]> = serde_json::from_str(poly).expect("polygon ring literal");
                let geo = crate::geometry::polygon_geojson(&ring);
                format!("('{}', '{}', '{}', '{}', {cap}, '{geo}')", code, name, desc, loc)
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                -- ST_SetSRID(..., 0): ST_GeomFromGeoJSON assumes WGS84; the shape columns are SRID 0 (canvas px).
                INSERT INTO work_centers (
                    code, name, description, location, capacity, is_active, shape, created_at, updated_at
                )
                SELECT v.code, v.name, v.description, v.location, v.capacity, TRUE, ST_SetSRID(ST_GeomFromGeoJSON(v.geo), 0), NOW(), NOW()
                FROM (VALUES
                    {center_rows}
                ) AS v(code, name, description, location, capacity, geo)
                WHERE NOT EXISTS (
                    SELECT 1 FROM work_centers wc WHERE wc.code = v.code
                );
                "#,
            ),
        )
        .await?;

        // ── 2. Stations (resolve the center by code) ───────────────────────
        let station_rows = STATIONS
            .iter()
            .map(|(center, code, name, kind, x, y, w, h)| {
                let ring = [[*x, *y], [*x + *w, *y], [*x + *w, *y + *h], [*x, *y + *h]];
                let geo = crate::geometry::polygon_geojson(&ring);
                format!("('{}', '{}', '{}', '{}', '{geo}')", center, code, name, kind)
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_stations (
                    work_center_id, code, name, kind, shape, is_active, created_at, updated_at
                )
                SELECT wc.id, v.code, v.name, v.kind, ST_SetSRID(ST_GeomFromGeoJSON(v.geo), 0), TRUE, NOW(), NOW()
                FROM (VALUES
                    {station_rows}
                ) AS v(center_code, code, name, kind, geo)
                JOIN work_centers wc ON wc.code = v.center_code
                ON CONFLICT (code) DO NOTHING;
                "#,
            ),
        )
        .await?;

        // Equipment instances and the consumed-stock decrement that follows them
        // live in d041 — this migration plants only centers and stations.

        Ok(())
    }

    // ── from d20261219_032_seed_work_orders.rs ──
    async fn seed_032_work_orders(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// (work_order_number, asset_code, quantity, priority, status, notes)
        const WORK_ORDERS: &[(&str, &str, i32, &str, &str, &str)] = &[
            ("WO-001", "ASSET-058", 1, "high", "in_progress", "First-stage integration — stage mate underway"),
            ("WO-002", "ASSET-058", 1, "medium", "quality_tests", "Stage structural acceptance tests"),
            ("WO-003", "ASSET-059", 4, "high", "in_progress", "First-stage engine build batch"),
            ("WO-004", "ASSET-059", 1, "medium", "rework", "Turbopump manifold reseal after leak check"),
            ("WO-005", "ASSET-060", 6, "low", "non_conformance", "Engine frame weld porosity flagged by NDT"),
            ("WO-006", "ASSET-060", 6, "medium", "completed", "Engine frame machining batch released to assembly"),
        ];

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

    // ── from d20261219_034_seed_work_instructions.rs ──
    async fn seed_034_work_instructions(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// (id, asset_code, title, version, description, content, status) — explicit
        /// ids in the 9100s: same trick as d032 (the identity sequence stays at 1).
        const INSTRUCTIONS: &[(i32, &str, &str, &str, &str, &str, &str)] = &[
            (
                9101, "ASSET-058", "Vehicle Stage-Mate Procedure", "1.0",
                "Lift and bolt-up of the first stage to the upper stage at the integration facility",
                "Covers stage-mate prep, alignment, and the bolt-up torque sequence for the full launch vehicle.",
                "approved",
            ),
            (
                9102, "ASSET-058", "Structural Acceptance Test Run", "1.0",
                "Static structural acceptance test of the mated vehicle",
                "Instrumentation, pressurization limits, and abort criteria for the structural acceptance test.",
                "approved",
            ),
            (
                9103, "ASSET-059", "Turbo-pump Engine Build", "1.0",
                "Build sequence for the in-house first-stage engine",
                "Turbopump, injector, and combustion chamber build with leak and spin checks.",
                "approved",
            ),
            (
                9104, "ASSET-059", "Turbopump Manifold Reseal", "1.0",
                "Reseal procedure after a leak-check failure on the manifold",
                "Troubleshooting and reseal of the turbopump manifold seals.",
                "approved",
            ),
            (
                9105, "ASSET-060", "Frame Weldment NDT Inspection", "1.0",
                "Non-destructive inspection of the engine frame weldments",
                "Dye penetrant and ultrasonic inspection of the critical thrust-path welds.",
                "approved",
            ),
            (
                9106, "ASSET-060", "Engine Frame Machining Batch", "1.0",
                "Machining batch for the engine frame thrust structure",
                "Mill and drill operations for the frame machining batch, released to assembly.",
                "approved",
            ),
            (
                9107, "ASSET-059", "First-Stage Engine Spin Test", "1.0",
                "Functional spin test of the completed first-stage engine",
                "Instrumentation, the run profile, and abort criteria for the engine spin test.",
                "draft",
            ),
            (
                9108, "ASSET-060", "Frame Weld Repair Procedure", "1.0",
                "Repair procedure for weld indications found during NDT",
                "Excavation, re-weld, and re-inspection of rejected frame weldments.",
                "draft",
            ),
            (
                9109, "ASSET-059", "Engine Leak Check Procedure", "1.0",
                "Pressurize-and-hold leak check of the assembled engine feed lines",
                "Rig-up, pressurization limits, hold times, and inspection criteria for the leak check.",
                "approved",
            ),
        ];

        /// (instruction_id, step_number, sub_number, work_center_code, description,
        /// required_tools, safety_precautions, quality_checkpoints, estimated_time minutes)
        ///
        /// `sub_number` 0 is the step itself, 1+ its children — children share the
        /// parent's `step_number` and are linked afterwards (see the UPDATE in `up`).
        /// The center code resolves to `work_center_id` by join, never a hardcoded id.
        /// Only 9103 nests, which is enough to exercise the feature end to end.
        const STEPS: &[(i32, i32, i32, &str, &str, &str, &str, &str, i32)] = &[
            // 9101 Vehicle Stage-Mate Procedure — one center, no handoff
            (9101, 1, 0, "WC-ASSY", "Verify stage-mate fixture level and clear of personnel", "Crane load cell, spirit level", "No personnel under suspended load", "Fixture level within 0.5 mm/m", 30),
            (9101, 2, 0, "WC-ASSY", "Lower first stage onto upper stage ring and pin alignment", "Overhead crane, alignment pins", "Two-person lift team, hard hats", "Alignment pins seated, gap under 1 mm", 90),
            (9101, 3, 0, "WC-ASSY", "Torque stage separation bolt pattern to spec", "Calibrated torque wrench, torque multiplier", "Lockout/tagout on crane", "Torque log signed, 100 percent fasteners verified", 120),
            // 9102 Structural Acceptance Test Run
            (9102, 1, 0, "WC-TEST", "Install strain gauges and load cells at test stations", "Strain gauge indicator, soldering kit", "ESD strap when handling instrumentation", "Channel count verified against test plan", 60),
            (9102, 2, 0, "WC-TEST", "Pressurize tanks to 100 percent flight limit while monitoring", "Pressurization panel, data recorder", "Evacuate test cell during pressurization", "No gauge reads beyond 95 percent of limit", 180),
            (9102, 3, 0, "WC-TEST", "Unload, inspect, and sign the test report", "Borescope, inspection lights", "Confined space entry permit", "Report signed by QA", 45),
            // 9103 Turbo-pump Engine Build — Machining hands off to Test & QA
            (9103, 1, 0, "WC-MACH", "Assemble turbopump housing with new gaskets", "Precision torque driver, gasket kit", "Solvent gloves, eye protection", "Torque values logged per fastener", 75),
            (9103, 1, 1, "WC-MACH", "Dry-fit housing halves and confirm gasket seating", "Feeler gauge, lifting fixture", "Two-person lift, hands clear of the parting line", "Gasket fully seated, no pinch points", 30),
            (9103, 1, 2, "WC-MACH", "Torque housing fasteners in star pattern to spec", "Calibrated torque driver", "Lockout/tagout on the test stand", "Torque log signed per fastener", 45),
            (9103, 2, 0, "WC-MACH", "Route feed plumbing and manifold lines", "Flaring tool, tube bender", "Verify oxygen cleanliness before LOX-side work", "Bend radius at least 3x tube diameter, no kinks", 90),
            (9103, 3, 0, "WC-TEST", "Run cold flow leak check at nominal pressure", "Leak check rig, pressure regulator", "Barricade test cell", "Zero visible leaks at hold pressure", 40),
            // 9104 Turbopump Manifold Reseal
            (9104, 1, 0, "WC-MACH", "Depressurize and drain the manifold lines", "Vent valve, drain container", "Verify zero pressure at gauge before loosening", "Pressure gauge reads zero", 25),
            (9104, 2, 0, "WC-MACH", "Replace manifold seals with new kit parts", "Seal pick kit, lubricant", "Nitrile gloves", "Seal part numbers match kit manifest", 50),
            (9104, 3, 0, "WC-TEST", "Repeat cold flow leak check", "Leak check rig", "Barricade test cell", "Zero leaks at hold pressure", 40),
            // 9105 Frame Weldment NDT Inspection — Welding hands off to Test & QA
            (9105, 1, 0, "WC-WELD", "Clean weld zones and apply dye penetrant", "Penetrant kit, lint-free wipes", "Solvent ventilation, gloves", "Penetrant dwell time observed", 45),
            (9105, 2, 0, "WC-TEST", "Ultrasonic scan thrust-path welds", "UT flaw detector, couplant", "Electrical safety near high-voltage probe", "No indications above baseline rejection", 90),
            (9105, 3, 0, "WC-TEST", "Document and disposition findings", "NDT report form", "None", "QA disposition signed", 30),
            // 9106 Engine Frame Machining Batch
            (9106, 1, 0, "WC-MACH", "Mill thrust-path faces to print", "CNC mill, edge finder", "Chip guard in place", "Surface finish within print", 120),
            (9106, 2, 0, "WC-MACH", "Drill and ream fastener holes", "Drill press, reamers", "Debias before hole start", "Hole positions within 0.05 mm", 80),
            (9106, 3, 0, "WC-MACH", "Deburr and final wash", "Deburr tool, wash station", "Eye protection during wash", "No burrs on mating faces", 35),
            // 9107 First-Stage Engine Spin Test — single center, unattached draft
            (9107, 1, 0, "WC-TEST", "Instrument the engine and mount it on the spin test stand", "Leak check rig, data recorder", "Barricade test cell", "Instrument channels verified against the test plan", 60),
            (9107, 2, 0, "WC-TEST", "Run the ramp profile to rated speed and hold", "Pressurization panel, data recorder", "Evacuate test cell during spin", "No vibration excursions beyond baseline", 90),
            (9107, 3, 0, "WC-TEST", "Shutdown, inspect, and sign the spin test report", "Borescope, inspection lights", "Confined space entry permit", "Report signed by QA", 30),
            // 9108 Frame Weld Repair Procedure — Welding hands off to Test & QA
            (9108, 1, 0, "WC-WELD", "Grind out the flagged weld and prepare the joint for repair", "Angle grinder, weld prep kit", "Hot work permit, fire watch", "Joint geometry matches the WPS", 45),
            (9108, 2, 0, "WC-WELD", "Re-weld the joint to the approved procedure", "TIG welder, filler rod", "Hot work permit", "Weld log signed, no porosity", 90),
            (9108, 3, 0, "WC-TEST", "Repeat NDT on the repaired weld and disposition", "UT flaw detector, couplant", "Electrical safety near high-voltage probe", "No indications above baseline rejection", 60),
            // 9109 Engine Leak Check Procedure — approved and unattached (what the WO form's dropdown offers); tool phrases reuse existing WC-TEST pairs so d037 derives nothing new
            (9109, 1, 0, "WC-TEST", "Connect the engine under test to the leak check rig", "Leak check rig, data recorder", "Barricade test cell", "Rig connections torqued and tagged", 45),
            (9109, 2, 0, "WC-TEST", "Pressurize to the hold limit and log the decay curve", "Pressurization panel, data recorder", "Evacuate test cell during pressurization", "Pressure decay within the acceptance rate", 60),
            (9109, 3, 0, "WC-TEST", "Inspect fittings and welds for indications at hold pressure", "Borescope, inspection lights", "Confined space entry permit", "No indications above baseline rejection", 30),
        ];

        /// (instruction_id, step_number, sub_number, station_code) — every seeded step
        /// pins an exact bench (2026-12-22: all seed data routes through work
        /// stations; spec
        /// `docs/specs/2026-12-20-work-instruction-station-queues-design.md`). The
        /// bench follows the job where the station name says so (torque → Torque
        /// Station, NDT → NDT Bench, deburr → Deburr & Wash Bench); where no name
        /// fits, the step lands on the nearest bench in its center. Cabinets
        /// (WS-CAB-*) shelve tools, never steps. The station code resolves to
        /// `work_station_id` by join, never a hardcoded id.
        const STATION_PINS: &[(i32, i32, i32, &str)] = &[
            // 9101 Vehicle Stage-Mate Procedure
            (9101, 1, 0, "WS-ASSY-07"), // Stage Mate Table
            (9101, 2, 0, "WS-ASSY-05"), // Hoist/Crane Bay
            (9101, 3, 0, "WS-ASSY-04"), // Torque Station
            // 9102 Structural Acceptance Test Run
            (9102, 1, 0, "WS-TEST-01"), // Engine Test Stand 1
            (9102, 2, 0, "WS-TEST-03"), // Structural Test Rig
            (9102, 3, 0, "WS-TEST-04"), // NDT Bench — inspect & sign
            // 9103 Turbo-pump Engine Build — the two original pins kept
            (9103, 1, 0, "WS-MACH-01"), // CNC Mill
            (9103, 1, 1, "WS-MACH-01"), // dry-fit, original pin
            (9103, 1, 2, "WS-MACH-03"), // torque sequence, original pin
            (9103, 2, 0, "WS-MACH-02"),
            (9103, 3, 0, "WS-TEST-02"), // Engine Test Stand 2 — cold flow leak check
            // 9104 Turbopump Manifold Reseal
            (9104, 1, 0, "WS-MACH-03"), // vent & drain — machine-side work
            (9104, 2, 0, "WS-MACH-04"), // seal swap — hand work at the bench
            (9104, 3, 0, "WS-TEST-02"), // same leak-check rig as 9103 step 3
            // 9105 Frame Weldment NDT Inspection
            (9105, 1, 0, "WS-WELD-01"),
            (9105, 2, 0, "WS-TEST-04"), // NDT Bench
            (9105, 3, 0, "WS-TEST-04"), // NDT Bench — disposition findings
            // 9106 Engine Frame Machining Batch
            (9106, 1, 0, "WS-MACH-01"), // CNC Mill
            (9106, 2, 0, "WS-MACH-02"),
            (9106, 3, 0, "WS-MACH-04"), // deburr & wash
            // 9107 First-Stage Engine Spin Test — unattached draft, pinned anyway
            (9107, 1, 0, "WS-TEST-01"), // Engine Test Stand 1
            (9107, 2, 0, "WS-TEST-02"), // Engine Test Stand 2
            (9107, 3, 0, "WS-TEST-03"), // Structural Test Rig
            // 9108 Frame Weld Repair Procedure — unattached draft
            (9108, 1, 0, "WS-WELD-02"),
            (9108, 2, 0, "WS-WELD-03"),
            (9108, 3, 0, "WS-TEST-04"), // NDT Bench — repeat inspection
            // 9109 Engine Leak Check Procedure — approved, unattached
            (9109, 1, 0, "WS-TEST-05"),
            (9109, 2, 0, "WS-TEST-06"),
            (9109, 3, 0, "WS-TEST-07"),
        ];

        /// (instruction_id, work_order_number) — the six attached instructions each
        /// attach to their 1:1 production WO, so all six WO cards' edit pages show a
        /// non-empty, approved instruction table on a fresh DB. 9107/9108 stay
        /// unattached drafts (absent from the WO form's approved-only dropdown);
        /// 9109 stays unattached and approved — the one row the dropdown offers.
        const ATTACHMENTS: &[(i32, &str)] = &[
            (9101, "WO-001"),
            (9102, "WO-002"),
            (9103, "WO-003"),
            (9104, "WO-004"),
            (9105, "WO-005"),
            (9106, "WO-006"),
        ];

        let rows = INSTRUCTIONS
            .iter()
            .map(|(id, asset, title, version, description, content, status)| {
                format!(
                    "({id}, '{asset}', '{title}', '{version}', '{description}', '{content}', '{status}'::work_instruction_status_type)"
                )
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_instructions (
                    id, asset_id, title, version, description, content, status, created_at, updated_at
                )
                SELECT v.id, a.id, v.title, v.version, v.description, v.content, v.status, NOW(), NOW()
                FROM (VALUES
                    {rows}
                ) AS v(id, asset_code, title, version, description, content, status)
                JOIN assets a ON a.asset_code = v.asset_code
                WHERE NOT EXISTS (
                    SELECT 1 FROM work_instructions wi WHERE wi.id = v.id
                );
                "#,
            ),
        )
        .await?;

        let step_rows = STEPS
            .iter()
            .map(|(wi_id, step_number, sub_number, center_code, description, tools, safety, checkpoints, est_time)| {
                format!(
                    "({wi_id}, {step_number}, {sub_number}, '{center_code}', '{description}', '{tools}', '{safety}', '{checkpoints}', {est_time})"
                )
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_instruction_steps (
                    work_instruction_id, step_number, sub_number, description, required_tools,
                    safety_precautions, quality_checkpoints, estimated_time, work_center_id,
                    created_at, updated_at
                )
                SELECT v.work_instruction_id, v.step_number, v.sub_number, v.description, v.required_tools,
                       v.safety_precautions, v.quality_checkpoints, v.estimated_time, wc.id, NOW(), NOW()
                FROM (VALUES
                    {step_rows}
                ) AS v(work_instruction_id, step_number, sub_number, center_code, description, required_tools, safety_precautions, quality_checkpoints, estimated_time)
                LEFT JOIN work_centers wc ON wc.code = v.center_code
                WHERE NOT EXISTS (
                    SELECT 1 FROM work_instruction_steps s
                    WHERE s.work_instruction_id = v.work_instruction_id
                      AND s.step_number = v.step_number
                      AND s.sub_number = v.sub_number
                );
                "#,
            ),
        )
        .await?;

        // Children link to their parent in a second pass: one INSERT ... SELECT
        // reads a pre-statement snapshot, so a child cannot see the parent row
        // the same statement is inserting.
        exec_raw_sql(
            manager,
            r#"
            UPDATE work_instruction_steps s
            SET parent_step_id = p.id
            FROM work_instruction_steps p
            WHERE p.work_instruction_id = s.work_instruction_id
              AND p.step_number = s.step_number
              AND p.sub_number = 0
              AND s.sub_number > 0
              AND s.parent_step_id IS NULL;
            "#,
        )
        .await?;

        // Station pins resolve by code and stay idempotent — the guard keeps a
        // re-run (or a hand-pinned row) from overwriting an existing pin.
        for (wi_id, step_number, sub_number, station_code) in STATION_PINS {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    UPDATE work_instruction_steps s
                    SET work_station_id = ws.id
                    FROM work_stations ws
                    WHERE ws.code = '{station_code}'
                      AND s.work_instruction_id = {wi_id}
                      AND s.step_number = {step_number}
                      AND s.sub_number = {sub_number}
                      AND s.work_station_id IS NULL;
                    "#,
                ),
            )
            .await?;
        }

        for (wi_id, wo_number) in ATTACHMENTS {
            exec_raw_sql(
                manager,
                &format!(
                    r#"
                    UPDATE work_instructions wi
                    SET work_order_id = wo.id, updated_at = NOW()
                    FROM work_orders wo
                    WHERE wo.work_order_number = '{wo_number}'
                      AND wi.id = {wi_id}
                      AND wi.work_order_id IS NULL;
                    "#,
                ),
            )
            .await?;
        }

        Ok(())
    }

    // ── from d20261220_039_seed_cabinets.rs ──
    async fn seed_039_cabinets(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// (center_code, code, name, kind, x, y, width, height) — 160×44 closets, two
        /// per center. Codes avoid the WS-CAB-01/02 the API test creates at runtime.
        /// Each rect is chosen from a band d030 leaves empty; the comment says which.
        const CABINETS: &[(&str, &str, &str, &str, i32, i32, i32, i32)] = &[
            // WC-MACH (L-shaped): both tucked under the floor's step edge (y=350),
            // either side of the clear lane between the machine row (ends y=190) and
            // the CMM row (starts y=430).
            ("WC-MACH", "WS-CAB-MACH-01", "Machining Tool Cabinet", "cabinet", 450, 306, 160, 44),
            ("WC-MACH", "WS-CAB-MACH-02", "Machining Tool Cabinet 2", "cabinet", 40, 306, 160, 44),
            // WC-WELD (900×550 rect): flush on the bottom wall; the bench row ends
            // y=480 and the 120px middle lane (y 200–320) is left clear for the
            // free-spot endpoint.
            ("WC-WELD", "WS-CAB-WELD-01", "Welding Tool Cabinet", "cabinet", 40, 506, 160, 44),
            ("WC-WELD", "WS-CAB-WELD-02", "Welding Tool Cabinet 2", "cabinet", 700, 506, 160, 44),
            // WC-COMP (U, opens up): top of each arm — the layup/infusion tables start
            // y=60, and the free-spot pockets live down in the crossbar (y 470–700).
            ("WC-COMP", "WS-CAB-COMP-01", "Composite Tool Cabinet", "cabinet", 40, 0, 160, 44),
            ("WC-COMP", "WS-CAB-COMP-02", "Composite Tool Cabinet 2", "cabinet", 690, 0, 160, 44),
            // WC-ASSY (T): top wall of the crossbar; the stands start y=60.
            ("WC-ASSY", "WS-CAB-ASSY-01", "Assembly Tool Cabinet", "cabinet", 40, 0, 160, 44),
            ("WC-ASSY", "WS-CAB-ASSY-02", "Assembly Tool Cabinet 2", "cabinet", 760, 0, 160, 44),
            // WC-TEST (hexagon): top wall, either side of the hex's sloped shoulders —
            // -02 sits inside the right shoulder's inset at y=44 (x ≈ 625).
            ("WC-TEST", "WS-CAB-TEST-01", "Test Tool Cabinet", "cabinet", 200, 0, 160, 44),
            ("WC-TEST", "WS-CAB-TEST-02", "Test Tool Cabinet 2", "cabinet", 420, 0, 160, 44),
        ];

        let mut rows = String::new();
        for (i, (center_code, code, name, kind, x, y, w, h)) in CABINETS.iter().enumerate() {
            if i > 0 {
                rows.push_str(",\n                    ");
            }
            // polygon_geojson closes the ring; the wrap keeps SRID 0 (see
            // geometry.rs — bare ST_GeomFromGeoJSON output is SRID 4326).
            let ring = [[*x, *y], [x + w, *y], [x + w, y + h], [*x, y + h]];
            rows.push_str(&format!(
                "('{center_code}', '{code}', '{name}', '{kind}', '{}')",
                crate::geometry::polygon_geojson(&ring)
            ));
        }
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_stations (
                    work_center_id, code, name, kind, shape, is_cabinet, is_active, created_at, updated_at
                )
                SELECT wc.id, v.code, v.name, v.kind, ST_SetSRID(ST_GeomFromGeoJSON(v.geo), 0), TRUE, TRUE, NOW(), NOW()
                FROM (VALUES
                    {rows}
                ) AS v(center_code, code, name, kind, geo)
                JOIN work_centers wc ON wc.code = v.center_code
                ON CONFLICT (code) DO NOTHING;
                "#
            ),
        )
        .await?;
        Ok(())
    }

    // ── from d20261220_037_seed_tools.rs ──
    async fn seed_037_tools(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// Hand tools every work center keeps on hand, whatever its steps say. Two of
        /// these double as step phrases (`soldering kit`, `Calibrated torque wrench`) on
        /// purpose — pass 1's find-or-create resolves them to the asset the steps
        /// already made, so a center that mentions the tool and one that doesn't share
        /// a type instead of growing near-twins.
        const COMMON_TOOLS: &[&str] = &[
            "Calibrated torque wrench",
            "Dial calipers",
            "ESD wrist strap",
            "Flat-head screwdriver set",
            "Hex key set",
            "Phillips screwdriver set",
            "Precision pliers",
            "soldering kit",
        ];

        /// (destination center code, source center code) — each destination takes one
        /// spare instance of every tool its source's steps mention. WC-COMP has no
        /// routed steps, so the pair it sources from contributes nothing; it still
        /// receives from WC-WELD. Add a row to retune the shop.
        const SPARE_SOURCES: &[(&str, &str)] = &[
            ("WC-WELD", "WC-MACH"),
            ("WC-COMP", "WC-WELD"),
            ("WC-ASSY", "WC-COMP"),
            ("WC-ASSY", "WC-TEST"),
            ("WC-TEST", "WC-ASSY"),
            ("WC-MACH", "WC-TEST"),
        ];

        /// Wraps a phrase list into a `VALUES` clause for `format!`.
        fn values_list(phrases: &[&str]) -> String {
            phrases
                .iter()
                .map(|p| format!("('{p}')"))
                .collect::<Vec<_>>()
                .join(", ")
        }

        /// Wraps the spare-source pairs into a `VALUES (dst_code, src_code)` clause.
        fn spare_values(pairs: &[(&str, &str)]) -> String {
            pairs
                .iter()
                .map(|(dst, src)| format!("('{dst}', '{src}')"))
                .collect::<Vec<_>>()
                .join(", ")
        }

        let common = values_list(COMMON_TOOLS);
        let spares = spare_values(SPARE_SOURCES);

        // Pass 1: one tool-type asset per missing phrase, over the steps' text
        // UNION the common list. An existing asset with the exact name wins (its
        // page is the right link target);
        // shortcut: TOOL-NNN codes are numbered over the phrases missing this
        // run, so a re-run after a manual delete could reuse a code —
        // harmless, asset_code carries no UNIQUE.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO assets (asset_code, name, category, unit_of_measure_id, created_at, updated_at)
                SELECT 'TOOL-' || lpad(rn::text, 3, '0'),
                       phrase,
                       'Tooling',
                       (SELECT id FROM unit_of_measures WHERE code = 'EA'),
                       NOW(), NOW()
                FROM (
                    SELECT phrase, row_number() OVER (ORDER BY phrase) AS rn
                    FROM (
                        SELECT DISTINCT p.phrase
                        FROM (
                            SELECT btrim(piece) AS phrase
                            FROM work_instruction_steps s,
                                 unnest(string_to_array(s.required_tools, ',')) AS piece
                            WHERE s.required_tools IS NOT NULL
                            UNION ALL
                            SELECT phrase FROM (VALUES {common}) AS c(phrase)
                        ) p
                        WHERE p.phrase <> ''
                          AND NOT EXISTS (SELECT 1 FROM assets a WHERE a.name = p.phrase)
                    ) missing
                ) numbered;
                "#
            ),
        )
        .await?;

        // Pass 2: one instance per (phrase, mentioning center). The lateral
        // join pins each phrase to the same asset pass 1 resolved to — the
        // lowest-id existing one — so reused and created types agree. The SN
        // column DEFAULT draws each instance's serial number. `ord` numbers the
        // rows within each center so the cabinet join below alternates them.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO tools (asset_id, work_center_id, work_station_id)
            SELECT a.id, m.work_center_id, cab.id
            FROM (
                SELECT phrase, work_center_id,
                       row_number() OVER (ORDER BY work_center_id, phrase) AS ord
                FROM (
                    SELECT DISTINCT btrim(piece) AS phrase, s.work_center_id
                    FROM work_instruction_steps s,
                         unnest(string_to_array(s.required_tools, ',')) AS piece
                    WHERE s.required_tools IS NOT NULL
                      AND btrim(piece) <> ''
                      AND s.work_center_id IS NOT NULL
                ) d
            ) m
            JOIN LATERAL (
                SELECT assets.id
                FROM assets
                WHERE assets.name = m.phrase
                ORDER BY assets.id
                LIMIT 1
            ) a ON TRUE
            LEFT JOIN LATERAL (
                SELECT ws.id,
                       row_number() OVER (ORDER BY ws.code) AS cab_rn,
                       count(*) OVER () AS cab_n
                FROM work_stations ws
                WHERE ws.work_center_id = m.work_center_id AND ws.is_cabinet
            ) cab ON cab.cab_rn = ((m.ord - 1) % cab.cab_n) + 1
            WHERE NOT EXISTS (
                SELECT 1 FROM tools x
                WHERE x.asset_id = a.id AND x.work_center_id = m.work_center_id
            );
            "#,
        )
        .await?;

        // Pass 2b: the common list in *every* center — this is what puts tools
        // on a floor with no routed steps (WC-COMP). Same asset resolution and
        // the same guard, so a center that already grew the type from its own
        // steps is left alone.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO tools (asset_id, work_center_id, work_station_id)
                SELECT a.id, wc.id, cab.id
                FROM (
                    SELECT phrase, row_number() OVER (ORDER BY phrase) AS ord
                    FROM (VALUES {common}) AS c(phrase)
                ) cm
                CROSS JOIN work_centers wc
                JOIN LATERAL (
                    SELECT assets.id
                    FROM assets
                    WHERE assets.name = cm.phrase
                    ORDER BY assets.id
                    LIMIT 1
                ) a ON TRUE
                LEFT JOIN LATERAL (
                    SELECT ws.id,
                           row_number() OVER (ORDER BY ws.code) AS cab_rn,
                           count(*) OVER () AS cab_n
                    FROM work_stations ws
                    WHERE ws.work_center_id = wc.id AND ws.is_cabinet
                ) cab ON cab.cab_rn = ((cm.ord - 1) % cab.cab_n) + 1
                WHERE NOT EXISTS (
                    SELECT 1 FROM tools x
                    WHERE x.asset_id = a.id AND x.work_center_id = wc.id
                );
                "#
            ),
        )
        .await?;

        // Pass 2c: one spare of each source center's specialty tools in the
        // paired destination. Runs after 2/2b so the guard sees their rows.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                WITH spare_pairs AS (
                    SELECT DISTINCT btrim(piece) AS phrase, x.dst_code
                    FROM (VALUES {spares}) AS x(dst_code, src_code)
                    JOIN work_centers src ON src.code = x.src_code
                    JOIN work_instruction_steps s ON s.work_center_id = src.id
                    CROSS JOIN LATERAL unnest(string_to_array(s.required_tools, ',')) AS piece
                    WHERE s.required_tools IS NOT NULL
                      AND btrim(piece) <> ''
                ),
                numbered AS (
                    SELECT phrase, dst_code,
                           row_number() OVER (PARTITION BY dst_code ORDER BY phrase) AS ord
                    FROM spare_pairs
                )
                INSERT INTO tools (asset_id, work_center_id, work_station_id)
                SELECT a.id, dst.id, cab.id
                FROM numbered n
                JOIN work_centers dst ON dst.code = n.dst_code
                JOIN LATERAL (
                    SELECT assets.id
                    FROM assets
                    WHERE assets.name = n.phrase
                    ORDER BY assets.id
                    LIMIT 1
                ) a ON TRUE
                LEFT JOIN LATERAL (
                    SELECT ws.id,
                           row_number() OVER (ORDER BY ws.code) AS cab_rn,
                           count(*) OVER () AS cab_n
                    FROM work_stations ws
                    WHERE ws.work_center_id = dst.id AND ws.is_cabinet
                ) cab ON cab.cab_rn = ((n.ord - 1) % cab.cab_n) + 1
                WHERE NOT EXISTS (
                    SELECT 1 FROM tools t
                    WHERE t.asset_id = a.id AND t.work_center_id = dst.id
                );
                "#
            ),
        )
        .await?;

        // Pass 3: one inventory aggregate per Tooling asset, committed rather
        // than free — every instance of it is shelved in a cabinet (pass 2/2b/2c),
        // so on-hand 1 reads as allocated 1 and available 0. Keeps the
        // "every asset has exactly one stock row" seed invariant.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO inventory (asset_id, quantity, quantity_allocated, updated_at)
            SELECT a.id, 1, 1, NOW()
            FROM assets a
            WHERE a.category = 'Tooling'
              AND NOT EXISTS (SELECT 1 FROM inventory i WHERE i.asset_id = a.id);
            "#,
        )
        .await?;

        // Pass 4: one ledger row per Tooling asset, shaped exactly like d029 §3's
        // equipment row — a serial, no supplier lot (a tool is shop equipment, not
        // received raw material) and no cage lot (it stands in a work-center
        // cabinet, not a cage bin). The serial keys off the asset id, since a
        // Tooling asset may be a reused non-`TOOL-` row.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO inventory_items (
                asset_id, quantity, quantity_allocated, serial_number,
                manufacture_date, created_at, updated_at
            )
            SELECT
                a.id, 1, 1, 'TOL-' || lpad(a.id::text, 4, '0') || '-S1',
                NOW() - INTERVAL '45 days', NOW(), NOW()
            FROM assets a
            WHERE a.category = 'Tooling'
              AND NOT EXISTS (
                  SELECT 1 FROM inventory_items ii WHERE ii.asset_id = a.id
              );
            "#,
        )
        .await?;
        Ok(())
    }

    // ── from d20261226_044_backfill_step_tools.rs ──
    async fn seed_044_backfill_step_tools(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {




        // 1) step_tools from the steps' own required_tools text.
        exec_raw_sql(
            manager,
            r#"INSERT INTO step_tools (step_id, tool_id)
               SELECT s.id, t.id
               FROM work_instruction_steps s
               CROSS JOIN LATERAL unnest(string_to_array(s.required_tools, ',')) AS phrase(raw)
               JOIN assets a ON a.name = btrim(phrase.raw)
               JOIN tools t ON t.asset_id = a.id AND t.work_center_id = s.work_center_id
               WHERE s.required_tools IS NOT NULL AND btrim(phrase.raw) <> ''
               ON CONFLICT DO NOTHING"#,
        )
        .await?;

        // 2) Top-level steps: deliver to the next top-level step's center.
        exec_raw_sql(
            manager,
            r#"UPDATE work_instruction_steps s
               SET deliver_to_location = COALESCE((
                   SELECT wc.name
                   FROM work_instruction_steps t
                   JOIN work_centers wc ON wc.id = t.work_center_id
                   WHERE t.work_instruction_id = s.work_instruction_id
                     AND t.parent_step_id IS NULL
                     AND (t.step_number, t.sub_number, t.id) > (s.step_number, s.sub_number, s.id)
                     ORDER BY t.step_number, t.sub_number, t.id
                     LIMIT 1
               ), 'Complete')
               WHERE s.parent_step_id IS NULL AND s.deliver_to_location IS NULL"#,
        )
        .await?;

        // 3) Children inherit their parent's deliver-to (parents already set).
        exec_raw_sql(
            manager,
            r#"UPDATE work_instruction_steps c
               SET deliver_to_location = p.deliver_to_location
               FROM work_instruction_steps p
               WHERE c.parent_step_id = p.id AND c.deliver_to_location IS NULL"#,
        )
        .await?;

        Ok(())
    }

    // ── from d20261224_041_seed_equipment.rs ──
    async fn seed_041_equipment(&self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {


        /// (station code, asset code) — one row per *physical machine*, so an asset may
        /// appear more than once. The first 31 are d030's old ASSIGNMENTS (§5.1 Station
        /// column, authoritative); the rest are second instances.
        const PLACED: &[(&str, &str)] = &[
            ("WS-MACH-01", "ASSET-087"),
            ("WS-MACH-02", "ASSET-088"),
            ("WS-MACH-03", "ASSET-089"),
            ("WS-MACH-04", "ASSET-092"),
            ("WS-MACH-04", "ASSET-093"),
            ("WS-MACH-05", "ASSET-090"),
            ("WS-MACH-05", "ASSET-091"),
            ("WS-WELD-01", "ASSET-094"),
            ("WS-WELD-01", "ASSET-097"),
            ("WS-WELD-02", "ASSET-095"),
            ("WS-WELD-02", "ASSET-096"),
            ("WS-WELD-04", "ASSET-099"),
            ("WS-WELD-05", "ASSET-098"),
            ("WS-COMP-01", "ASSET-104"),
            ("WS-COMP-03", "ASSET-101"),
            ("WS-COMP-04", "ASSET-100"),
            ("WS-COMP-05", "ASSET-102"),
            ("WS-COMP-06", "ASSET-103"),
            ("WS-ASSY-01", "ASSET-108"),
            ("WS-ASSY-02", "ASSET-110"),
            ("WS-ASSY-03", "ASSET-111"),
            ("WS-ASSY-04", "ASSET-106"),
            ("WS-ASSY-05", "ASSET-105"),
            ("WS-ASSY-06", "ASSET-109"),
            ("WS-ASSY-07", "ASSET-107"),
            ("WS-TEST-01", "ASSET-115"),
            ("WS-TEST-01", "ASSET-112"),
            ("WS-TEST-04", "ASSET-113"),
            ("WS-TEST-05", "ASSET-114"),
            ("WS-TEST-06", "ASSET-117"),
            ("WS-TEST-07", "ASSET-116"),
            // ── Second instances ──
            // Six types span two centers that both perform the operation: deburr/grind,
            // inspection & NDT, thrust-structure test, weigh, lift.
            ("WS-WELD-05", "ASSET-093"), // Bench grinder — WC-MACH deburrs, WC-WELD grinds/blends
            ("WS-MACH-05", "ASSET-113"), // NDT flaw detector — inspection spans both centers
            ("WS-TEST-04", "ASSET-091"), // Surface plate & inspection set
            ("WS-TEST-03", "ASSET-110"), // Thrust jig — built at WC-ASSY, proven at WC-TEST
            ("WS-MACH-06", "ASSET-117"), // Bench scale — weigh incoming stock, not just finished goods
            ("WS-MACH-06", "ASSET-105"), // 5t hoist — lift stock at the staging bay
            // Shared and portable machines: a second bay in the same center.
            ("WS-WELD-03", "ASSET-099"), // Weld fixture table
            ("WS-WELD-06", "ASSET-097"), // Fume extraction — the hood needs its own
            ("WS-COMP-02", "ASSET-104"), // Bagging kit — layup table 2
            ("WS-ASSY-07", "ASSET-106"), // Torque wrench set
            ("WS-ASSY-01", "ASSET-107"), // Jack set
            ("WS-TEST-02", "ASSET-112"), // DAQ — engine test stand 2
        ];

        /// One unit of these six types, left unplaced. Every one of them has exactly one
        /// placed instance above, so the station picker has something to offer and the
        /// "several instances of one asset" case is visible without hand-creating rows.
        ///
        /// Unplaced means *binned*, not missing: each one lands in CAGE-D1 / LOT-EQP-01,
        /// via the `inventory_lot_id` column m20261224_042 adds.
        const SPARES: &[&str] = &[
            "ASSET-087", "ASSET-088", "ASSET-089", "ASSET-094", "ASSET-100", "ASSET-116",
        ];

        let placed_rows = PLACED
            .iter()
            .map(|(station, asset)| format!("('{}', '{}')", station, asset))
            .collect::<Vec<_>>()
            .join(",\n                   ");

        // ── 1. Placed instances (resolve station + center by code) ──────────
        // The center is derived from the station row, never hardcoded, so moving
        // a station in the seed can never leave its equipment behind.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO equipment (
                    asset_id, work_center_id, work_station_id, description, created_at, updated_at
                )
                SELECT a.id, ws.work_center_id, ws.id, a.description, NOW(), NOW()
                FROM (VALUES
                    {placed_rows}
                ) AS v(station_code, asset_code)
                JOIN work_stations ws ON ws.code = v.station_code
                JOIN assets a ON a.asset_code = v.asset_code
                -- Station-scoped, not asset-scoped: several instances of one
                -- machine type may be placed, and the same type may sit at two
                -- stations. Tools guards on (asset_id, work_center_id) likewise.
                WHERE NOT EXISTS (
                    SELECT 1 FROM equipment e
                    WHERE e.asset_id = a.id AND e.work_station_id = ws.id
                );
                "#,
            ),
        )
        .await?;

        let spare_rows = SPARES
            .iter()
            .map(|asset| format!("('{asset}')"))
            .collect::<Vec<_>>()
            .join(", ");

        // ── 2. Unplaced spares — one extra instance of each spare type ──────
        // Guarded on "no unplaced row yet", so a re-run adds nothing whether the
        // spare is still on the shelf or has been placed by hand.
        //
        // The lot resolves through its *cage*, not on the number alone:
        // `uq_inventory_lots_cage_lot` is `UNIQUE (cage_id, lot_number)`, so a
        // duplicate number in another cage would fan this insert out.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO equipment (asset_id, description, inventory_lot_id, created_at, updated_at)
                SELECT a.id, a.description, l.id, NOW(), NOW()
                FROM (VALUES {spare_rows}) AS v(asset_code)
                JOIN assets a ON a.asset_code = v.asset_code
                JOIN cages c ON c.code = 'CAGE-D1'
                JOIN inventory_lots l ON l.cage_id = c.id AND l.lot_number = 'LOT-EQP-01'
                WHERE NOT EXISTS (
                    SELECT 1 FROM equipment e
                    WHERE e.asset_id = a.id AND e.work_station_id IS NULL
                );
                "#,
            ),
        )
        .await?;

        Ok(())
    }
}
