use crate::models::production_runs::{ActiveModel, Entity as ProductionRun, Model as ProductionRunModel, Column};
use sea_orm::*;

/// Retrieves all production runs from the database
///
/// # Args
/// * `db` - Database connection
///
/// # Returns
/// * `Result<Vec<ProductionRunModel>>` - Vector of all production_runs or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn get_all_production_runs(db: &DatabaseConnection) -> Result<Vec<ProductionRunModel>, DbErr> {
    ProductionRun::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/// Retrieves a production run by ID from the database
///
/// # Args
/// * `db` - Database connection
/// * `id` - Production run ID to retrieve
///
/// # Returns
/// * `Result<Option<ProductionRunModel>>` - Production run if found, None if not found, or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn get_production_run_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<ProductionRunModel>, DbErr> {
    ProductionRun::find_by_id(id)
        .one(db)
        .await
}

/// Creates a new production run in the database
///
/// # Args
/// * `db` - Database connection
/// * `production_run_data` - Data for creating a new production run
///
/// # Returns
/// * `Result<ProductionRunModel>` - The created production run or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn create_production_run(db: &DatabaseConnection, production_run_data: &ActiveModel) -> Result<ProductionRunModel, DbErr> {
    production_run_data.clone().insert(db).await
}

/// Updates an existing production run in the database
///
/// # Args
/// * `db` - Database connection
/// * `id` - Production run ID to update
/// * `production_run_data` - Data for updating the production run
///
/// # Returns
/// * `Result<Option<ProductionRunModel>>` - Updated production run if found, None if not found, or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn update_production_run(db: &DatabaseConnection, id: i32, production_run_data: &ActiveModel) -> Result<Option<ProductionRunModel>, DbErr> {
    let production_run = ProductionRun::find_by_id(id).one(db).await?;

    if let Some(production_run) = production_run {
        // Update the existing production run
        let mut production_run_model: ActiveModel = production_run.into();

        if let ActiveValue::Set(manufacturing_order_id) = &production_run_data.manufacturing_order_id {
            production_run_model.manufacturing_order_id = ActiveValue::Set(manufacturing_order_id.clone());
        }
        if let ActiveValue::Set(work_center_id) = &production_run_data.work_center_id {
            production_run_model.work_center_id = ActiveValue::Set(work_center_id.clone());
        }
        if let ActiveValue::Set(operator_id) = &production_run_data.operator_id {
            production_run_model.operator_id = ActiveValue::Set(operator_id.clone());
        }
        if let ActiveValue::Set(start_time) = &production_run_data.start_time {
            production_run_model.start_time = ActiveValue::Set(start_time.clone());
        }
        if let ActiveValue::Set(end_time) = &production_run_data.end_time {
            production_run_model.end_time = ActiveValue::Set(end_time.clone());
        }
        if let ActiveValue::Set(actual_quantity) = &production_run_data.actual_quantity {
            production_run_model.actual_quantity = ActiveValue::Set(actual_quantity.clone());
        }
        if let ActiveValue::Set(status) = &production_run_data.status {
            production_run_model.status = ActiveValue::Set(status.clone());
        }
        if let ActiveValue::Set(notes) = &production_run_data.notes {
            production_run_model.notes = ActiveValue::Set(notes.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        production_run_model.updated_at = ActiveValue::Set(now);

        let updated = production_run_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/// Deletes a production run from the database
///
/// # Args
/// * `db` - Database connection
/// * `id` - Production run ID to delete
///
/// # Returns
/// * `Result<bool>` - True if the production run was deleted, false if not found, or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn delete_production_run(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = ProductionRun::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
