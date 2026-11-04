use crate::models::purchase_orders::{ActiveModel, Entity as PurchaseOrder, Model as PurchaseOrderModel, Column};
use sea_orm::*;

/**
Retrieves all purchase orders from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<PurchaseOrderModel>>` - Vector of all purchase orders or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_purchase_orders(db: &DatabaseConnection) -> Result<Vec<PurchaseOrderModel>, DbErr> {
    PurchaseOrder::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a purchase order by ID from the database

# Args
* `db` - Database connection
* `id` - Purchase order ID to retrieve

# Returns
* `Result<Option<PurchaseOrderModel>>` - Purchase order if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_purchase_order_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<PurchaseOrderModel>, DbErr> {
    PurchaseOrder::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new purchase order in the database

# Args
* `db` - Database connection
* `purchase_order_data` - Data for creating a new purchase order

# Returns
* `Result<PurchaseOrderModel>` - The created purchase order or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_purchase_order(db: &DatabaseConnection, purchase_order_data: &ActiveModel) -> Result<PurchaseOrderModel, DbErr> {
    purchase_order_data.clone().insert(db).await
}

/**
Updates an existing purchase order in the database

# Args
* `db` - Database connection
* `id` - Purchase order ID to update
* `purchase_order_data` - Data for updating the purchase order

# Returns
* `Result<Option<PurchaseOrderModel>>` - Updated purchase order if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_purchase_order(db: &DatabaseConnection, id: i32, purchase_order_data: &ActiveModel) -> Result<Option<PurchaseOrderModel>, DbErr> {
    let purchase_order = PurchaseOrder::find_by_id(id).one(db).await?;

    if let Some(purchase_order) = purchase_order {
        // Update the existing purchase order
        let mut purchase_order_model: ActiveModel = purchase_order.into();

        // Copy values from purchase_order_data to purchase_order_model
        if let ActiveValue::Set(po_number) = &purchase_order_data.po_number {
            purchase_order_model.po_number = ActiveValue::Set(po_number.clone());
        }
        if let ActiveValue::Set(supplier_name) = &purchase_order_data.supplier_name {
            purchase_order_model.supplier_name = ActiveValue::Set(supplier_name.clone());
        }
        if let ActiveValue::Set(supplier_id) = &purchase_order_data.supplier_id {
            purchase_order_model.supplier_id = ActiveValue::Set(supplier_id.clone());
        }
        if let ActiveValue::Set(status) = &purchase_order_data.status {
            purchase_order_model.status = ActiveValue::Set(status.clone());
        }
        if let ActiveValue::Set(order_date) = &purchase_order_data.order_date {
            purchase_order_model.order_date = ActiveValue::Set(order_date.clone());
        }
        if let ActiveValue::Set(delivery_date) = &purchase_order_data.delivery_date {
            purchase_order_model.delivery_date = ActiveValue::Set(delivery_date.clone());
        }
        if let ActiveValue::Set(total_amount) = &purchase_order_data.total_amount {
            purchase_order_model.total_amount = ActiveValue::Set(total_amount.clone());
        }
        if let ActiveValue::Set(currency) = &purchase_order_data.currency {
            purchase_order_model.currency = ActiveValue::Set(currency.clone());
        }
        if let ActiveValue::Set(notes) = &purchase_order_data.notes {
            purchase_order_model.notes = ActiveValue::Set(notes.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        purchase_order_model.updated_at = ActiveValue::Set(now);

        let updated = purchase_order_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a purchase order from the database

# Args
* `db` - Database connection
* `id` - Purchase order ID to delete

# Returns
* `Result<bool>` - True if purchase order was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_purchase_order(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = PurchaseOrder::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
