/// Replaces the generic demo seed with a realistic MES story: building a
/// **rocket upper stage (with fairing)** plus a **factory floor control
/// station**, from purchased raw material and COTS electronics up to two
/// top-level in-house product trees.
///
/// The old seed (`ASSET-001`..`ASSET-018` + the 13 BOMs from
/// `d20250602_005_bom_seed_data` and `d20261207_012_seed_purchased_assets`)
/// is deleted here rather than by editing those files — they have already run
/// on every existing database, and this migration reconciles fresh and
/// existing databases to the same end state.
///
/// Roll-up rules this seed is shaped around (see `rolled_up_costs`):
/// * no BOM lists its own subject asset (the old seed's `final_product`
///   self-reference would poison recursive costing);
/// * every make asset either owns a BOM or is a priced leaf — an unpriced
///   asset with no BOM would silently vanish from totals;
/// * five purchased assets are deliberately **unpriced** (`unit_cost` NULL —
///   the purchase is not finalized), which exercises the partial-sum +
///   "· N unpriced" hint end to end.
///
/// `down()` removes everything inserted here; the old generic seed is NOT
/// restored (a replacement seed cannot un-delete what it deleted).

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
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

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Items → BOMs → assets, then the vendor (only once nothing references
        // it — `assets.vendor_id` cascades, so a blind DELETE would take any
        // user-created mainframe-adjacent assets with it). The old generic seed
        // stays deleted; see the file doc-comment.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                DELETE FROM xbom_items WHERE xbom_id IN (
                    SELECT id FROM xboms WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({new}))
                );
                DELETE FROM xboms WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({new}));
                DELETE FROM assets WHERE asset_code IN ({new});
                DELETE FROM vendors v WHERE v.vendor_name = 'Zenith Systems'
                    AND NOT EXISTS (SELECT 1 FROM assets a WHERE a.vendor_id = v.id);
                "#,
                new = NEW_ASSET_CODES,
            ),
        )
        .await?;

        Ok(())
    }
}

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

/// The 39 assets this migration inserts (down() deletes exactly these — an
/// enumerated list, not a code range, so a hand-entered asset can never fall
/// inside the rollback).
const NEW_ASSET_CODES: &str = "'ASSET-019', 'ASSET-020', 'ASSET-021', 'ASSET-022', 'ASSET-023', \
     'ASSET-024', 'ASSET-025', 'ASSET-026', 'ASSET-027', 'ASSET-028', 'ASSET-029', 'ASSET-030', \
     'ASSET-031', 'ASSET-032', 'ASSET-033', 'ASSET-034', 'ASSET-035', 'ASSET-036', 'ASSET-037', \
     'ASSET-038', 'ASSET-039', 'ASSET-040', 'ASSET-041', 'ASSET-042', 'ASSET-043', 'ASSET-044', \
     'ASSET-045', 'ASSET-046', 'ASSET-047', 'ASSET-048', 'ASSET-049', 'ASSET-050', 'ASSET-051', \
     'ASSET-052', 'ASSET-053', 'ASSET-054', 'ASSET-055', 'ASSET-056', 'ASSET-057'";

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
