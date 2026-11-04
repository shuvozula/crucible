use crate::models::work_instruction_steps::{ActiveModel, Entity as WorkInstructionStep, Model as WorkInstructionStepModel, Column};
use sea_orm::*;

/**
Retrieves all work instruction steps from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<WorkInstructionStepModel>>` - Vector of all work_instruction_steps or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_work_instruction_steps(db: &DatabaseConnection) -> Result<Vec<WorkInstructionStepModel>, DbErr> {
    WorkInstructionStep::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a work instruction step by ID from the database

# Args
* `db` - Database connection
* `id` - Work instruction step ID to retrieve

# Returns
* `Result<Option<WorkInstructionStepModel>>` - Work instruction step if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_instruction_step_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<WorkInstructionStepModel>, DbErr> {
    WorkInstructionStep::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new work instruction step in the database

# Args
* `db` - Database connection
* `work_instruction_step_data` - Data for creating a new work instruction step

# Returns
* `Result<WorkInstructionStepModel>` - The created work instruction step or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_work_instruction_step(db: &DatabaseConnection, work_instruction_step_data: &ActiveModel) -> Result<WorkInstructionStepModel, DbErr> {
    work_instruction_step_data.clone().insert(db).await
}

/**
Updates an existing work instruction step in the database

# Args
* `db` - Database connection
* `id` - Work instruction step ID to update
* `work_instruction_step_data` - Data for updating the work instruction step

# Returns
* `Result<Option<WorkInstructionStepModel>>` - Updated work instruction step if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_work_instruction_step(db: &DatabaseConnection, id: i32, work_instruction_step_data: &ActiveModel) -> Result<Option<WorkInstructionStepModel>, DbErr> {
    let work_instruction_step = WorkInstructionStep::find_by_id(id).one(db).await?;

    if let Some(work_instruction_step) = work_instruction_step {
        // Update the existing work instruction step
        let mut work_instruction_step_model: ActiveModel = work_instruction_step.into();

        if let ActiveValue::Set(work_instruction_id) = &work_instruction_step_data.work_instruction_id {
            work_instruction_step_model.work_instruction_id = ActiveValue::Set(work_instruction_id.clone());
        }
        if let ActiveValue::Set(step_number) = &work_instruction_step_data.step_number {
            work_instruction_step_model.step_number = ActiveValue::Set(step_number.clone());
        }
        if let ActiveValue::Set(description) = &work_instruction_step_data.description {
            work_instruction_step_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(required_tools) = &work_instruction_step_data.required_tools {
            work_instruction_step_model.required_tools = ActiveValue::Set(required_tools.clone());
        }
        if let ActiveValue::Set(safety_precautions) = &work_instruction_step_data.safety_precautions {
            work_instruction_step_model.safety_precautions = ActiveValue::Set(safety_precautions.clone());
        }
        if let ActiveValue::Set(quality_checkpoints) = &work_instruction_step_data.quality_checkpoints {
            work_instruction_step_model.quality_checkpoints = ActiveValue::Set(quality_checkpoints.clone());
        }
        if let ActiveValue::Set(estimated_time) = &work_instruction_step_data.estimated_time {
            work_instruction_step_model.estimated_time = ActiveValue::Set(estimated_time.clone());
        }
        if let ActiveValue::Set(sequence_number) = &work_instruction_step_data.sequence_number {
            work_instruction_step_model.sequence_number = ActiveValue::Set(sequence_number.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        work_instruction_step_model.updated_at = ActiveValue::Set(now);

        let updated = work_instruction_step_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a work instruction step from the database

# Args
* `db` - Database connection
* `id` - Work instruction step ID to delete

# Returns
* `Result<bool>` - True if the work instruction step was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_work_instruction_step(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = WorkInstructionStep::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
