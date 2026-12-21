use crate::models::work_instruction_steps::{Column as StepColumn, Entity as WorkInstructionStep, Model as WorkInstructionStepModel};
use crate::models::work_instructions::{ActiveModel, Column, Entity as WorkInstruction, Model as WorkInstructionModel};
use crate::models::work_centers::Entity as WorkCenter;
use crate::models::work_orders::Entity as WorkOrder;
use crate::models::work_stations::Entity as WorkStation;
use sea_orm::*;
use std::collections::HashMap;

/**
Retrieves all work instructions from the catalog

# Args
* `db` - Database connection

# Returns
* `Result<Vec<WorkInstructionModel>>` - Vector of all work instructions or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_work_instructions(db: &DatabaseConnection) -> Result<Vec<WorkInstructionModel>, DbErr> {
    WorkInstruction::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves the work instructions attached to one work order

# Args
* `db` - Database connection
* `work_order_id` - Work order ID whose attached instructions to retrieve

# Returns
* `Result<Vec<WorkInstructionModel>>` - Vector of attached work instructions or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_instructions_for_work_order(db: &DatabaseConnection, work_order_id: i32) -> Result<Vec<WorkInstructionModel>, DbErr> {
    WorkInstruction::find()
        .filter(Column::WorkOrderId.eq(work_order_id))
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a work instruction by ID from the database

# Args
* `db` - Database connection
* `id` - Work instruction ID to retrieve

# Returns
* `Result<Option<WorkInstructionModel>>` - Work instruction if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_instruction_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<WorkInstructionModel>, DbErr> {
    WorkInstruction::find_by_id(id).one(db).await
}

/**
Creates a new work instruction in the catalog

# Args
* `db` - Database connection
* `work_instruction_data` - Data for creating a new work instruction

# Returns
* `Result<WorkInstructionModel>` - The created work instruction or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_work_instruction(db: &DatabaseConnection, work_instruction_data: &ActiveModel) -> Result<WorkInstructionModel, DbErr> {
    work_instruction_data.clone().insert(db).await
}

/**
Updates an existing work instruction in the database.

Merges only the fields the API sets (`status`, `work_order_id`,
`approved_at`); everything else stays as stored.

# Args
* `db` - Database connection
* `id` - Work instruction ID to update
* `work_instruction_data` - Data for updating the work instruction

# Returns
* `Result<Option<WorkInstructionModel>>` - Updated work instruction if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_work_instruction(db: &DatabaseConnection, id: i32, work_instruction_data: &ActiveModel) -> Result<Option<WorkInstructionModel>, DbErr> {
    let work_instruction = WorkInstruction::find_by_id(id).one(db).await?;

    if let Some(work_instruction) = work_instruction {
        // Update the existing work instruction
        let mut work_instruction_model: ActiveModel = work_instruction.into();

        if let ActiveValue::Set(status) = &work_instruction_data.status {
            work_instruction_model.status = ActiveValue::Set(*status);
        }
        if let ActiveValue::Set(work_order_id) = &work_instruction_data.work_order_id {
            work_instruction_model.work_order_id = ActiveValue::Set(work_order_id.clone());
        }
        if let ActiveValue::Set(approved_at) = &work_instruction_data.approved_at {
            work_instruction_model.approved_at = ActiveValue::Set(approved_at.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        work_instruction_model.updated_at = ActiveValue::Set(now);

        let updated = work_instruction_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Retrieves the steps of one work instruction, in run order: parent steps and
their children interleaved by `(step_number, sub_number, id)`.

# Args
* `db` - Database connection
* `instruction_id` - Work instruction ID whose steps to retrieve

# Returns
* `Result<Vec<WorkInstructionStepModel>>` - Vector of steps (empty for an unknown instruction) or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_instruction_steps(db: &DatabaseConnection, instruction_id: i32) -> Result<Vec<WorkInstructionStepModel>, DbErr> {
    WorkInstructionStep::find()
        .filter(StepColumn::WorkInstructionId.eq(instruction_id))
        .order_by(StepColumn::StepNumber, Order::Asc)
        .order_by(StepColumn::SubNumber, Order::Asc)
        .order_by(StepColumn::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves work-instruction steps enriched with their work center, instruction
and work order — the rows behind step routing (spec
`docs/specs/2026-12-20-work-instruction-step-routing-design.md`). One endpoint
serves both the instruction page's grouping and a center's "Routed work"
panel, so neither surface has to fetch per work order.

Enrichment is a map join, not a SQL join: three small full-table reads and an
in-Rust lookup, matching `work_centers_service::shape_map`.

# Args
* `db` - Database connection
* `work_center_id` - Only steps routed to this center, if given
* `work_order_id` - Only steps of instructions attached to this work order, if given

# Returns
* `Result<Vec<serde_json::Value>>` - One object per step, in run order

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_routing_steps(
    db: &DatabaseConnection,
    work_center_id: Option<i32>,
    work_order_id: Option<i32>,
) -> Result<Vec<serde_json::Value>, DbErr> {
    let mut query = WorkInstructionStep::find();
    if let Some(wc_id) = work_center_id {
        query = query.filter(StepColumn::WorkCenterId.eq(wc_id));
    }
    // Steps carry no work-order link of their own; the instruction does.
    if let Some(wo_id) = work_order_id {
        let instruction_ids: Vec<i32> = WorkInstruction::find()
            .filter(Column::WorkOrderId.eq(wo_id))
            .all(db)
            .await?
            .into_iter()
            .map(|i| i.id)
            .collect();
        // `is_in` with no ids would emit an empty IN list.
        if instruction_ids.is_empty() {
            return Ok(vec![]);
        }
        query = query.filter(StepColumn::WorkInstructionId.is_in(instruction_ids));
    }

    let steps = query
        .order_by(StepColumn::StepNumber, Order::Asc)
        .order_by(StepColumn::SubNumber, Order::Asc)
        .order_by(StepColumn::Id, Order::Asc)
        .all(db)
        .await?;

    let centers: HashMap<i32, (String, String)> = WorkCenter::find()
        .all(db)
        .await?
        .into_iter()
        .map(|c| (c.id, (c.code, c.name)))
        .collect();
    let stations: HashMap<i32, (String, String)> = WorkStation::find()
        .all(db)
        .await?
        .into_iter()
        .map(|s| (s.id, (s.code, s.name)))
        .collect();
    let instructions: HashMap<i32, (Option<i32>, String)> = WorkInstruction::find()
        .all(db)
        .await?
        .into_iter()
        .map(|i| (i.id, (i.work_order_id, i.title)))
        .collect();
    let orders: HashMap<i32, String> = WorkOrder::find()
        .all(db)
        .await?
        .into_iter()
        .map(|o| (o.id, o.work_order_number))
        .collect();

    Ok(steps
        .iter()
        .map(|s| {
            let center = s.work_center_id.and_then(|id| centers.get(&id));
            let station = s.work_station_id.and_then(|id| stations.get(&id));
            let instruction = instructions.get(&s.work_instruction_id);
            serde_json::json!({
                "id": s.id,
                "work_instruction_id": s.work_instruction_id,
                "instruction_title": instruction.map(|i| &i.1),
                "work_order_id": instruction.and_then(|i| i.0),
                "work_order_number": instruction.and_then(|i| i.0).and_then(|wo| orders.get(&wo)),
                "step_number": s.step_number,
                "sub_number": s.sub_number,
                "parent_step_id": s.parent_step_id,
                "description": s.description,
                "required_tools": s.required_tools,
                "safety_precautions": s.safety_precautions,
                "quality_checkpoints": s.quality_checkpoints,
                "estimated_time": s.estimated_time,
                "work_center_id": s.work_center_id,
                "work_center_code": center.map(|c| &c.0),
                "work_center_name": center.map(|c| &c.1),
                "work_station_id": s.work_station_id,
                "work_station_code": station.map(|st| &st.0),
                "work_station_name": station.map(|st| &st.1),
            })
        })
        .collect())
}