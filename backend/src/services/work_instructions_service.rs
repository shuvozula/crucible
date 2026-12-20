use crate::models::work_instruction_steps::{Column as StepColumn, Entity as WorkInstructionStep, Model as WorkInstructionStepModel};
use crate::models::work_instructions::{ActiveModel, Column, Entity as WorkInstruction, Model as WorkInstructionModel};
use sea_orm::*;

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
Retrieves the steps of one work instruction, ordered by step number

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
        .all(db)
        .await
}