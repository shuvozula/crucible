use crate::models::xbom_items::{ActiveModel, Entity as XbomItem, Model as XbomItemModel, Column};
use sea_orm::*;

/**
Retrieves all XBOM items from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<XbomItemModel>>` - Vector of all xbom_items or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_xbom_items(db: &DatabaseConnection) -> Result<Vec<XbomItemModel>, DbErr> {
    XbomItem::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves an XBOM item by ID from the database

# Args
* `db` - Database connection
* `id` - XBOM item ID to retrieve

# Returns
* `Result<Option<XbomItemModel>>` - XBOM item if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_xbom_item_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<XbomItemModel>, DbErr> {
    XbomItem::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new XBOM item in the database

# Args
* `db` - Database connection
* `xbom_items_data` - Data for creating a new XBOM item

# Returns
* `Result<XbomItemModel>` - The created XBOM item or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_xbom_item(db: &DatabaseConnection, xbom_items_data: &ActiveModel) -> Result<XbomItemModel, DbErr> {
    xbom_items_data.clone().insert(db).await
}

/**
Updates an existing XBOM item in the database

# Args
* `db` - Database connection
* `id` - XBOM item ID to update
* `xbom_items_data` - Data for updating the XBOM item

# Returns
* `Result<Option<XbomItemModel>>` - Updated XBOM item if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_xbom_item(db: &DatabaseConnection, id: i32, xbom_items_data: &ActiveModel) -> Result<Option<XbomItemModel>, DbErr> {
    let xbom_item = XbomItem::find_by_id(id).one(db).await?;

    if let Some(xbom_item) = xbom_item {
        // Update the existing XBOM item
        let mut xbom_item_model: ActiveModel = xbom_item.into();

        // Copy values from xbom_items_data to xbom_item_model
        if let ActiveValue::Set(xbom_id) = &xbom_items_data.xbom_id {
            xbom_item_model.xbom_id = ActiveValue::Set(xbom_id.clone());
        }
        if let ActiveValue::Set(component_asset_id) = &xbom_items_data.component_asset_id {
            xbom_item_model.component_asset_id = ActiveValue::Set(component_asset_id.clone());
        }
        if let ActiveValue::Set(quantity) = &xbom_items_data.quantity {
            xbom_item_model.quantity = ActiveValue::Set(quantity.clone());
        }
        if let ActiveValue::Set(unit_of_measure_id) = &xbom_items_data.unit_of_measure_id {
            xbom_item_model.unit_of_measure_id = ActiveValue::Set(unit_of_measure_id.clone());
        }
        if let ActiveValue::Set(reference_designator_id) = &xbom_items_data.reference_designator_id {
            xbom_item_model.reference_designator_id = ActiveValue::Set(reference_designator_id.clone());
        }
        if let ActiveValue::Set(bom_level) = &xbom_items_data.bom_level {
            xbom_item_model.bom_level = ActiveValue::Set(bom_level.clone());
        }
        if let ActiveValue::Set(sequence_number) = &xbom_items_data.sequence_number {
            xbom_item_model.sequence_number = ActiveValue::Set(sequence_number.clone());
        }
        if let ActiveValue::Set(notes) = &xbom_items_data.notes {
            xbom_item_model.notes = ActiveValue::Set(notes.clone());
        }

        let updated = xbom_item_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a XBOM item from the database

# Args
* `db` - Database connection
* `id` - XBOM item ID to delete

# Returns
* `Result<bool>` - True if the XBOM item was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_xbom_item(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = XbomItem::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
