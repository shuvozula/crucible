use crate::models::work_orders::{ActiveModel, Entity as WorkOrder, Model as WorkOrderModel, Column};
use sea_orm::*;

/**
Retrieves all work orders from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<WorkOrderModel>>` - Vector of all work orders or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_work_orders(db: &DatabaseConnection) -> Result<Vec<WorkOrderModel>, DbErr> {
    WorkOrder::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a work order by ID from the database

# Args
* `db` - Database connection
* `id` - Work order ID to retrieve

# Returns
* `Result<Option<WorkOrderModel>>` - Work order if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_order_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<WorkOrderModel>, DbErr> {
    WorkOrder::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new work order in the database

# Args
* `db` - Database connection
* `work_order_data` - Data for creating a new work order

# Returns
* `Result<WorkOrderModel>` - The created work order or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_work_order(db: &DatabaseConnection, work_order_data: &ActiveModel) -> Result<WorkOrderModel, DbErr> {
    work_order_data.clone().insert(db).await
}

/**
Updates an existing work order in the database

# Args
* `db` - Database connection
* `id` - Work order ID to update
* `work_order_data` - Data for updating the work order

# Returns
* `Result<Option<WorkOrderModel>>` - Updated work order if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_work_order(db: &DatabaseConnection, id: i32, work_order_data: &ActiveModel) -> Result<Option<WorkOrderModel>, DbErr> {
    let work_order = WorkOrder::find_by_id(id).one(db).await?;

    if let Some(work_order) = work_order {
        // Update the existing work order
        let mut work_order_model: ActiveModel = work_order.into();

        if let ActiveValue::Set(work_order_number) = &work_order_data.work_order_number {
            work_order_model.work_order_number = ActiveValue::Set(work_order_number.clone());
        }
        if let ActiveValue::Set(work_instruction_id) = &work_order_data.work_instruction_id {
            work_order_model.work_instruction_id = ActiveValue::Set(work_instruction_id.clone());
        }
        if let ActiveValue::Set(work_center_id) = &work_order_data.work_center_id {
            work_order_model.work_center_id = ActiveValue::Set(work_center_id.clone());
        }
        if let ActiveValue::Set(product_id) = &work_order_data.product_id {
            work_order_model.product_id = ActiveValue::Set(product_id.clone());
        }
        if let ActiveValue::Set(asset_id) = &work_order_data.asset_id {
            work_order_model.asset_id = ActiveValue::Set(asset_id.clone());
        }
        if let ActiveValue::Set(quantity) = &work_order_data.quantity {
            work_order_model.quantity = ActiveValue::Set(quantity.clone());
        }
        if let ActiveValue::Set(priority) = &work_order_data.priority {
            work_order_model.priority = ActiveValue::Set(priority.clone());
        }
        if let ActiveValue::Set(status) = &work_order_data.status {
            work_order_model.status = ActiveValue::Set(status.clone());
        }
        if let ActiveValue::Set(planned_start_date) = &work_order_data.planned_start_date {
            work_order_model.planned_start_date = ActiveValue::Set(planned_start_date.clone());
        }
        if let ActiveValue::Set(planned_end_date) = &work_order_data.planned_end_date {
            work_order_model.planned_end_date = ActiveValue::Set(planned_end_date.clone());
        }
        if let ActiveValue::Set(actual_start_date) = &work_order_data.actual_start_date {
            work_order_model.actual_start_date = ActiveValue::Set(actual_start_date.clone());
        }
        if let ActiveValue::Set(actual_end_date) = &work_order_data.actual_end_date {
            work_order_model.actual_end_date = ActiveValue::Set(actual_end_date.clone());
        }
        if let ActiveValue::Set(assigned_to) = &work_order_data.assigned_to {
            work_order_model.assigned_to = ActiveValue::Set(assigned_to.clone());
        }
        if let ActiveValue::Set(notes) = &work_order_data.notes {
            work_order_model.notes = ActiveValue::Set(notes.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        work_order_model.updated_at = ActiveValue::Set(now);

        let updated = work_order_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a work order from the database

# Args
* `db` - Database connection
* `id` - Work order ID to delete

# Returns
* `Result<bool>` - True if work order was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_work_order(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = WorkOrder::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
