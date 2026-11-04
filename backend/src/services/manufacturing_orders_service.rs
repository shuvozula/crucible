use crate::models::manufacturing_orders::{ActiveModel, Entity as ManufacturingOrder, Model as ManufacturingOrderModel, Column};
use sea_orm::*;

/**
Retrieves all manufacturing orders from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<ManufacturingOrderModel>>` - Vector of all manufacturing orders or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_manufacturing_orders(db: &DatabaseConnection) -> Result<Vec<ManufacturingOrderModel>, DbErr> {
    ManufacturingOrder::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a manufacturing order by ID from the database

# Args
* `db` - Database connection
* `id` - Manufacturing order ID to retrieve

# Returns
* `Result<Option<ManufacturingOrderModel>>` - Manufacturing order if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_manufacturing_order_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<ManufacturingOrderModel>, DbErr> {
    ManufacturingOrder::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new manufacturing order in the database

# Args
* `db` - Database connection
* `manufacturing_order_data` - Data for creating a new manufacturing order

# Returns
* `Result<ManufacturingOrderModel>` - The created manufacturing order or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_manufacturing_order(db: &DatabaseConnection, manufacturing_order_data: &ActiveModel) -> Result<ManufacturingOrderModel, DbErr> {
    manufacturing_order_data.clone().insert(db).await
}

/**
Updates an existing manufacturing order in the database

# Args
* `db` - Database connection
* `id` - Manufacturing order ID to update
* `manufacturing_order_data` - Data for updating the manufacturing order

# Returns
* `Result<Option<ManufacturingOrderModel>>` - Updated manufacturing order if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_manufacturing_order(db: &DatabaseConnection, id: i32, manufacturing_order_data: &ActiveModel) -> Result<Option<ManufacturingOrderModel>, DbErr> {
    let manufacturing_order = ManufacturingOrder::find_by_id(id).one(db).await?;

    if let Some(manufacturing_order) = manufacturing_order {
        // Update the existing manufacturing order
        let mut manufacturing_order_model: ActiveModel = manufacturing_order.into();

        // Copy values from manufacturing_order_data to manufacturing_order_model
        if let ActiveValue::Set(mo_number) = &manufacturing_order_data.mo_number {
            manufacturing_order_model.mo_number = ActiveValue::Set(mo_number.clone());
        }
        if let ActiveValue::Set(work_order_id) = &manufacturing_order_data.work_order_id {
            manufacturing_order_model.work_order_id = ActiveValue::Set(work_order_id.clone());
        }
        if let ActiveValue::Set(asset_id) = &manufacturing_order_data.asset_id {
            manufacturing_order_model.asset_id = ActiveValue::Set(asset_id.clone());
        }
        if let ActiveValue::Set(quantity) = &manufacturing_order_data.quantity {
            manufacturing_order_model.quantity = ActiveValue::Set(quantity.clone());
        }
        if let ActiveValue::Set(status) = &manufacturing_order_data.status {
            manufacturing_order_model.status = ActiveValue::Set(status.clone());
        }
        if let ActiveValue::Set(planned_start_date) = &manufacturing_order_data.planned_start_date {
            manufacturing_order_model.planned_start_date = ActiveValue::Set(planned_start_date.clone());
        }
        if let ActiveValue::Set(planned_end_date) = &manufacturing_order_data.planned_end_date {
            manufacturing_order_model.planned_end_date = ActiveValue::Set(planned_end_date.clone());
        }
        if let ActiveValue::Set(actual_start_date) = &manufacturing_order_data.actual_start_date {
            manufacturing_order_model.actual_start_date = ActiveValue::Set(actual_start_date.clone());
        }
        if let ActiveValue::Set(actual_end_date) = &manufacturing_order_data.actual_end_date {
            manufacturing_order_model.actual_end_date = ActiveValue::Set(actual_end_date.clone());
        }
        if let ActiveValue::Set(work_center_id) = &manufacturing_order_data.work_center_id {
            manufacturing_order_model.work_center_id = ActiveValue::Set(work_center_id.clone());
        }
        if let ActiveValue::Set(assigned_to) = &manufacturing_order_data.assigned_to {
            manufacturing_order_model.assigned_to = ActiveValue::Set(assigned_to.clone());
        }
        if let ActiveValue::Set(notes) = &manufacturing_order_data.notes {
            manufacturing_order_model.notes = ActiveValue::Set(notes.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        manufacturing_order_model.updated_at = ActiveValue::Set(now);

        let updated = manufacturing_order_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/// Deletes a manufacturing order from the database
///
/// # Args
/// * `db` - Database connection
/// * `id` - Manufacturing order ID to delete
///
/// # Returns
/// * `Result<bool>` - True if manufacturing order was deleted, false if not found, or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn delete_manufacturing_order(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = ManufacturingOrder::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
