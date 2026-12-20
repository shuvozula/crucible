//! Seeds the work-instruction catalog and its steps (Work-Orders ToDo flow,
//! spec `docs/specs/2026-12-19-work-order-todo-and-instructions-design.md`):
//! six instructions across the three production assets (ASSET-058/059/060),
//! each with three steps, and attaches two of them to the d032 work orders
//! so the WO board's edit page shows non-empty instruction tables on a
//! fresh DB.
//!
//! Statuses mix approved/active with two drafts: the ToDo → In Progress
//! gate needs a draft an operator can approve in-app to unblock a WO.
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
        "draft",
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
        "draft",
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
        "active",
    ),
];

/// (instruction_id, step_number, description, required_tools, safety_precautions,
/// quality_checkpoints, estimated_time minutes)
const STEPS: &[(i32, i32, &str, &str, &str, &str, i32)] = &[
    // 9101 Vehicle Stage-Mate Procedure
    (9101, 1, "Verify stage-mate fixture level and clear of personnel", "Crane load cell, spirit level", "No personnel under suspended load", "Fixture level within 0.5 mm/m", 30),
    (9101, 2, "Lower first stage onto upper stage ring and pin alignment", "Overhead crane, alignment pins", "Two-person lift team, hard hats", "Alignment pins seated, gap under 1 mm", 90),
    (9101, 3, "Torque stage separation bolt pattern to spec", "Calibrated torque wrench, torque multiplier", "Lockout/tagout on crane", "Torque log signed, 100 percent fasteners verified", 120),
    // 9102 Structural Acceptance Test Run
    (9102, 1, "Install strain gauges and load cells at test stations", "Strain gauge indicator, soldering kit", "ESD strap when handling instrumentation", "Channel count verified against test plan", 60),
    (9102, 2, "Pressurize tanks to 100 percent flight limit while monitoring", "Pressurization panel, data recorder", "Evacuate test cell during pressurization", "No gauge reads beyond 95 percent of limit", 180),
    (9102, 3, "Unload, inspect, and sign the test report", "Borescope, inspection lights", "Confined space entry permit", "Report signed by QA", 45),
    // 9103 Turbo-pump Engine Build
    (9103, 1, "Assemble turbopump housing with new gaskets", "Precision torque driver, gasket kit", "Solvent gloves, eye protection", "Torque values logged per fastener", 75),
    (9103, 2, "Route feed plumbing and manifold lines", "Flaring tool, tube bender", "Verify oxygen cleanliness before LOX-side work", "Bend radius at least 3x tube diameter, no kinks", 90),
    (9103, 3, "Run cold flow leak check at nominal pressure", "Leak check rig, pressure regulator", "Barricade test cell", "Zero visible leaks at hold pressure", 40),
    // 9104 Turbopump Manifold Reseal
    (9104, 1, "Depressurize and drain the manifold lines", "Vent valve, drain container", "Verify zero pressure at gauge before loosening", "Pressure gauge reads zero", 25),
    (9104, 2, "Replace manifold seals with new kit parts", "Seal pick kit, lubricant", "Nitrile gloves", "Seal part numbers match kit manifest", 50),
    (9104, 3, "Repeat cold flow leak check", "Leak check rig", "Barricade test cell", "Zero leaks at hold pressure", 40),
    // 9105 Frame Weldment NDT Inspection
    (9105, 1, "Clean weld zones and apply dye penetrant", "Penetrant kit, lint-free wipes", "Solvent ventilation, gloves", "Penetrant dwell time observed", 45),
    (9105, 2, "Ultrasonic scan thrust-path welds", "UT flaw detector, couplant", "Electrical safety near high-voltage probe", "No indications above baseline rejection", 90),
    (9105, 3, "Document and disposition findings", "NDT report form", "None", "QA disposition signed", 30),
    // 9106 Engine Frame Machining Batch
    (9106, 1, "Mill thrust-path faces to print", "CNC mill, edge finder", "Chip guard in place", "Surface finish within print", 120),
    (9106, 2, "Drill and ream fastener holes", "Drill press, reamers", "Debias before hole start", "Hole positions within 0.05 mm", 80),
    (9106, 3, "Deburr and final wash", "Deburr tool, wash station", "Eye protection during wash", "No burrs on mating faces", 35),
];

/// (instruction_id, work_order_number) — the pre-attached demo rows: the
/// engine build instruction hangs off WO-003 and the NDT inspection off
/// WO-005, so those cards' edit pages show a non-empty table on a fresh DB.
const ATTACHMENTS: &[(i32, &str)] = &[
    (9103, "WO-003"),
    (9105, "WO-005"),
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
            .map(|(wi_id, step_number, description, tools, safety, checkpoints, est_time)| {
                format!(
                    "({wi_id}, {step_number}, '{description}', '{tools}', '{safety}', '{checkpoints}', {est_time})"
                )
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_instruction_steps (
                    work_instruction_id, step_number, description, required_tools,
                    safety_precautions, quality_checkpoints, estimated_time, created_at, updated_at
                )
                SELECT v.work_instruction_id, v.step_number, v.description, v.required_tools,
                       v.safety_precautions, v.quality_checkpoints, v.estimated_time, NOW(), NOW()
                FROM (VALUES
                    {step_rows}
                ) AS v(work_instruction_id, step_number, description, required_tools, safety_precautions, quality_checkpoints, estimated_time)
                WHERE NOT EXISTS (
                    SELECT 1 FROM work_instruction_steps s
                    WHERE s.work_instruction_id = v.work_instruction_id
                      AND s.step_number = v.step_number
                );
                "#,
            ),
        )
        .await?;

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