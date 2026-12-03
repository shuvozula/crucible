use crate::models::mbom_items::{ActiveModel, Entity as MbomItem, Model as MbomItemModel, Column};
use sea_orm::*;

/**
Retrieves all MBOM items from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<MbomItemModel>>` - Vector of all mbom_items or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_mbom_items(db: &DatabaseConnection) -> Result<Vec<MbomItemModel>, DbErr> {
    MbomItem::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves an MBOM item by ID from the database

# Args
* `db` - Database connection
* `id` - MBOM item ID to retrieve

# Returns
* `Result<Option<MbomItemModel>>` - MBOM item if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_mbom_item_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<MbomItemModel>, DbErr> {
    MbomItem::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new MBOM item in the database

# Args
* `db` - Database connection
* `mbom_items_data` - Data for creating a new MBOM item

# Returns
* `Result<MbomItemModel>` - The created MBOM item or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_mbom_item(db: &DatabaseConnection, mbom_items_data: &ActiveModel) -> Result<MbomItemModel, DbErr> {
    mbom_items_data.clone().insert(db).await
}

/**
Updates an existing MBOM item in the database

# Args
* `db` - Database connection
* `id` - MBOM item ID to update
* `mbom_items_data` - Data for updating the MBOM item

# Returns
* `Result<Option<MbomItemModel>>` - Updated MBOM item if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_mbom_item(db: &DatabaseConnection, id: i32, mbom_items_data: &ActiveModel) -> Result<Option<MbomItemModel>, DbErr> {
    let mbom_item = MbomItem::find_by_id(id).one(db).await?;

    if let Some(mbom_item) = mbom_item {
        // Update the existing MBOM item
        let mut mbom_item_model: ActiveModel = mbom_item.into();

        // Copy values from mbom_items_data to mbom_item_model
        if let ActiveValue::Set(mbom_id) = &mbom_items_data.mbom_id {
            mbom_item_model.mbom_id = ActiveValue::Set(mbom_id.clone());
        }
        if let ActiveValue::Set(component_asset_id) = &mbom_items_data.component_asset_id {
            mbom_item_model.component_asset_id = ActiveValue::Set(component_asset_id.clone());
        }
        if let ActiveValue::Set(quantity) = &mbom_items_data.quantity {
            mbom_item_model.quantity = ActiveValue::Set(quantity.clone());
        }
        if let ActiveValue::Set(unit_of_measure_id) = &mbom_items_data.unit_of_measure_id {
            mbom_item_model.unit_of_measure_id = ActiveValue::Set(unit_of_measure_id.clone());
        }
        if let ActiveValue::Set(reference_designator_id) = &mbom_items_data.reference_designator_id {
            mbom_item_model.reference_designator_id = ActiveValue::Set(reference_designator_id.clone());
        }
        if let ActiveValue::Set(bom_level) = &mbom_items_data.bom_level {
            mbom_item_model.bom_level = ActiveValue::Set(bom_level.clone());
        }
        if let ActiveValue::Set(sequence_number) = &mbom_items_data.sequence_number {
            mbom_item_model.sequence_number = ActiveValue::Set(sequence_number.clone());
        }
        if let ActiveValue::Set(notes) = &mbom_items_data.notes {
            mbom_item_model.notes = ActiveValue::Set(notes.clone());
        }

        let updated = mbom_item_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a MBOM item from the database

# Args
* `db` - Database connection
* `id` - MBOM item ID to delete

# Returns
* `Result<bool>` - True if the MBOM item was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_mbom_item(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = MbomItem::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
