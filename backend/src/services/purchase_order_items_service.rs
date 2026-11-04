use crate::models::purchase_order_items::{ActiveModel, Entity as PurchaseOrderItem, Model as PurchaseOrderItemModel, Column};
use sea_orm::*;

/**
Retrieves all purchase order items from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<PurchaseOrderItemModel>>` - Vector of all purchase_order_items or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_purchase_order_items(db: &DatabaseConnection) -> Result<Vec<PurchaseOrderItemModel>, DbErr> {
    PurchaseOrderItem::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a purchase order item by ID from the database

# Args
* `db` - Database connection
* `id` - Purchase order item ID to retrieve

# Returns
* `Result<Option<PurchaseOrderItemModel>>` - Purchase order item if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_purchase_order_item_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<PurchaseOrderItemModel>, DbErr> {
    PurchaseOrderItem::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new purchase order item in the database

# Args
* `db` - Database connection
* `purchase_order_item_data` - Data for creating a new purchase order item

# Returns
* `Result<PurchaseOrderItemModel>` - The created purchase order item or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_purchase_order_item(db: &DatabaseConnection, purchase_order_item_data: &ActiveModel) -> Result<PurchaseOrderItemModel, DbErr> {
    purchase_order_item_data.clone().insert(db).await
}

/**
Updates an existing purchase order item in the database

# Args
* `db` - Database connection
* `id` - Purchase order item ID to update
* `purchase_order_item_data` - Data for updating the purchase order item

# Returns
* `Result<Option<PurchaseOrderItemModel>>` - Updated purchase order item if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_purchase_order_item(db: &DatabaseConnection, id: i32, purchase_order_item_data: &ActiveModel) -> Result<Option<PurchaseOrderItemModel>, DbErr> {
    let purchase_order_item = PurchaseOrderItem::find_by_id(id).one(db).await?;

    if let Some(purchase_order_item) = purchase_order_item {
        // Update the existing purchase order item
        let mut purchase_order_item_model: ActiveModel = purchase_order_item.into();

        if let ActiveValue::Set(purchase_order_id) = &purchase_order_item_data.purchase_order_id {
            purchase_order_item_model.purchase_order_id = ActiveValue::Set(purchase_order_id.clone());
        }
        if let ActiveValue::Set(asset_id) = &purchase_order_item_data.asset_id {
            purchase_order_item_model.asset_id = ActiveValue::Set(asset_id.clone());
        }
        if let ActiveValue::Set(product_id) = &purchase_order_item_data.product_id {
            purchase_order_item_model.product_id = ActiveValue::Set(product_id.clone());
        }
        if let ActiveValue::Set(quantity) = &purchase_order_item_data.quantity {
            purchase_order_item_model.quantity = ActiveValue::Set(quantity.clone());
        }
        if let ActiveValue::Set(unit_price) = &purchase_order_item_data.unit_price {
            purchase_order_item_model.unit_price = ActiveValue::Set(unit_price.clone());
        }
        if let ActiveValue::Set(total_price) = &purchase_order_item_data.total_price {
            purchase_order_item_model.total_price = ActiveValue::Set(total_price.clone());
        }
        if let ActiveValue::Set(delivery_date) = &purchase_order_item_data.delivery_date {
            purchase_order_item_model.delivery_date = ActiveValue::Set(delivery_date.clone());
        }
        if let ActiveValue::Set(notes) = &purchase_order_item_data.notes {
            purchase_order_item_model.notes = ActiveValue::Set(notes.clone());
        }

        let updated = purchase_order_item_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a purchase order item from the database

# Args
* `db` - Database connection
* `id` - Purchase order item ID to delete

# Returns
* `Result<bool>` - True if the purchase order item was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_purchase_order_item(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = PurchaseOrderItem::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
