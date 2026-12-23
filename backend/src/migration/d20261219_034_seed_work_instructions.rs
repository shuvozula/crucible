//! Seeds the work-instruction catalog and its steps (Work-Orders ToDo flow,
//! spec `docs/specs/2026-12-19-work-order-todo-and-instructions-design.md`):
//! nine instructions across the three production assets (ASSET-058/059/060).
//! Six attach 1:1 to the d032 work orders — all approved, so every WO card's
//! edit page shows a non-empty instruction table and the ToDo → In Progress
//! gate passes on a fresh DB. Two (9107/9108) stay unattached drafts — absent
//! from the WO form's approved-only dropdown — and one (9109) is approved and
//! unattached: the one row that dropdown offers. Three steps each, plus two
//! child steps under 9103.
//!
//! Steps are tagged with a work center (spec
//! `docs/specs/2026-12-20-work-instruction-step-routing-design.md`) so the
//! demo routes across centers: 9103 Machining → Test & QA, 9105 Welding →
//! Test & QA. 9103 also nests, exercising child steps end to end, and every
//! step pins an exact bench — all seed data routes through work stations
//! (2026-12-22; spec
//! `docs/specs/2026-12-20-work-instruction-station-queues-design.md`).
//!
//! The `active` status is gone from the app (the PG enum keeps the legacy
//! value); approved is the gate's only clearing status.
//!
//! Runs after m033 in the Migrator vector (which adds the `work_order_id`
//! column the attachments set), before m026's column drop (stays last).
//!
//! House discipline: const array + `exec_raw_sql`, resolve asset ids by
//! `asset_code`, idempotent via `WHERE NOT EXISTS` on the explicit ids,
//! `down()` enumerates exactly the ids inserted.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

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

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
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

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let ids = INSTRUCTIONS
            .iter()
            .map(|(id, ..)| id.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        // Steps first (the FK may not cascade on every path), then the
        // instructions themselves.
        exec_raw_sql(
            manager,
            &format!("DELETE FROM work_instruction_steps WHERE work_instruction_id IN ({ids});"),
        )
        .await?;
        exec_raw_sql(
            manager,
            &format!("DELETE FROM work_instructions WHERE id IN ({ids});"),
        )
        .await?;

        Ok(())
    }
}