/// Migration that seeds reference data for the new lookup tables created by m20250101_002_bom_prep_schema.
/// This runs AFTER all schema migrations so tables exist when seeds are inserted.

use sea_orm_migration::prelude::*;
use sea_orm::ActiveValue;
use sea_orm::ActiveModelTrait;
use std::string::ToString;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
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

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Delete seed data in reverse order
        exec_raw_sql(manager, "DELETE FROM asset_versions").await?;
        exec_raw_sql(manager, "DELETE FROM reference_designators").await?;
        exec_raw_sql(manager, "DELETE FROM vendors").await?;

        Ok(())
    }
}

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
