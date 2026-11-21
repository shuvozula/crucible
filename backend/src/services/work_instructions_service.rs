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
    let existing_work_instruction = get_work_instruction_by_id(db, id).await?;

    match existing_work_instruction {
        Some(_) => {
            // Update the existing record
            let updated_work_instruction = work_instruction_data.clone().update(db).await?;
            Ok(Some(updated_work_instruction))
        }
        None => {
            // Return None if record doesn't exist
            Ok(None)
        }
    }
}

/**
Deletes a work instruction from the database

# Args
* `db` - Database connection
* `id` - Work instruction ID to delete

# Returns
* `Result<bool>` - True if record was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_work_instruction(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = WorkInstruction::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}