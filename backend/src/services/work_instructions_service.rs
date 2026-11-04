use crate::models::work_instructions::{ActiveModel, Entity as WorkInstruction, Model as WorkInstructionModel, Column};
use sea_orm::*;

/**
Retrieves all work instructions from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<WorkInstructionModel>>` - Vector of all work_instructions or database error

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
    WorkInstruction::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new work instruction in the database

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
Updates an existing work instruction in the database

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

        if let ActiveValue::Set(asset_id) = &work_instruction_data.asset_id {
            work_instruction_model.asset_id = ActiveValue::Set(asset_id.clone());
        }
        if let ActiveValue::Set(product_id) = &work_instruction_data.product_id {
            work_instruction_model.product_id = ActiveValue::Set(product_id.clone());
        }
        if let ActiveValue::Set(version) = &work_instruction_data.version {
            work_instruction_model.version = ActiveValue::Set(version.clone());
        }
        if let ActiveValue::Set(title) = &work_instruction_data.title {
            work_instruction_model.title = ActiveValue::Set(title.clone());
        }
        if let ActiveValue::Set(description) = &work_instruction_data.description {
            work_instruction_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(content) = &work_instruction_data.content {
            work_instruction_model.content = ActiveValue::Set(content.clone());
        }
        if let ActiveValue::Set(status) = &work_instruction_data.status {
            work_instruction_model.status = ActiveValue::Set(status.clone());
        }
        if let ActiveValue::Set(approved_by) = &work_instruction_data.approved_by {
            work_instruction_model.approved_by = ActiveValue::Set(approved_by.clone());
        }
        if let ActiveValue::Set(approved_at) = &work_instruction_data.approved_at {
            work_instruction_model.approved_at = ActiveValue::Set(approved_at.clone());
        }
        if let ActiveValue::Set(effective_date) = &work_instruction_data.effective_date {
            work_instruction_model.effective_date = ActiveValue::Set(effective_date.clone());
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
Deletes a work instruction from the database

# Args
* `db` - Database connection
* `id` - Work instruction ID to delete

# Returns
* `Result<bool>` - True if the work instruction was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_work_instruction(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = WorkInstruction::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
