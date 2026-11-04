use crate::models::work_centers::{ActiveModel, Entity as WorkCenter, Model as WorkCenterModel, Column};
use sea_orm::*;

/**
Retrieves all work centers from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<WorkCenterModel>>` - Vector of all work centers or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_work_centers(db: &DatabaseConnection) -> Result<Vec<WorkCenterModel>, DbErr> {
    WorkCenter::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a work center by ID from the database

# Args
* `db` - Database connection
* `id` - Work center ID to retrieve

# Returns
* `Result<Option<WorkCenterModel>>` - Work center if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_center_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<WorkCenterModel>, DbErr> {
    WorkCenter::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new work center in the database

# Args
* `db` - Database connection
* `work_center_data` - Data for creating a new work center

# Returns
* `Result<WorkCenterModel>` - The created work center or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_work_center(db: &DatabaseConnection, work_center_data: &ActiveModel) -> Result<WorkCenterModel, DbErr> {
    work_center_data.clone().insert(db).await
}

/**
Updates an existing work center in the database

# Args
* `db` - Database connection
* `id` - Work center ID to update
* `work_center_data` - Data for updating the work center

# Returns
* `Result<Option<WorkCenterModel>>` - Updated work center if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_work_center(db: &DatabaseConnection, id: i32, work_center_data: &ActiveModel) -> Result<Option<WorkCenterModel>, DbErr> {
    let work_center = WorkCenter::find_by_id(id).one(db).await?;

    if let Some(work_center) = work_center {
        // Update the existing work center
        let mut work_center_model: ActiveModel = work_center.into();

        // Copy values from work_center_data to work_center_model
        if let ActiveValue::Set(code) = &work_center_data.code {
            work_center_model.code = ActiveValue::Set(code.clone());
        }
        if let ActiveValue::Set(name) = &work_center_data.name {
            work_center_model.name = ActiveValue::Set(name.clone());
        }
        if let ActiveValue::Set(description) = &work_center_data.description {
            work_center_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(location) = &work_center_data.location {
            work_center_model.location = ActiveValue::Set(location.clone());
        }
        if let ActiveValue::Set(capacity) = &work_center_data.capacity {
            work_center_model.capacity = ActiveValue::Set(capacity.clone());
        }
        if let ActiveValue::Set(is_active) = &work_center_data.is_active {
            work_center_model.is_active = ActiveValue::Set(is_active.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        work_center_model.updated_at = ActiveValue::Set(now);

        let updated = work_center_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a work center from the database

# Args
* `db` - Database connection
* `id` - Work center ID to delete

# Returns
* `Result<bool>` - True if work center was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_work_center(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = WorkCenter::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
