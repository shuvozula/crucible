use chrono::Utc;

use crate::models::inventory::{ActiveModel, Entity as Inventory, Model as InventoryModel, Column};
use sea_orm::*;

/// Retrieves all inventory rows from the database, ordered by asset id.
pub async fn get_all_inventory(db: &DatabaseConnection) -> Result<Vec<InventoryModel>, DbErr> {
    Inventory::find()
        .order_by(Column::AssetId, Order::Asc)
        .all(db)
        .await
}

/// Retrieves an inventory row by ID from the database.
pub async fn get_inventory_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<InventoryModel>, DbErr> {
    Inventory::find_by_id(id).one(db).await
}

/// Finds the stock row for `asset_id`, if any.
///
/// Backs the 422 that stops two stock rows claiming one asset: `uq_inventory_asset_id`
/// would otherwise reject the second insert with a raw Postgres violation string.
pub async fn find_inventory_for_asset(db: &DatabaseConnection, asset_id: i32) -> Result<Option<InventoryModel>, DbErr> {
    Inventory::find()
        .filter(Column::AssetId.eq(asset_id))
        .one(db)
        .await
}

/// Creates a new inventory row in the database.
pub async fn create_inventory(db: &DatabaseConnection, data: &ActiveModel) -> Result<InventoryModel, DbErr> {
    data.clone().insert(db).await
}

/// Sets the on-hand and allocated counts of an existing inventory row.
///
/// `asset_id` is deliberately not a parameter — moving a stock row to a different
/// asset is delete-and-re-add, not an update. `quantity_allocated` is validated
/// in `api/inventory.rs` (a 422, not a driver error); the service only writes.
pub async fn update_inventory_counts(
    db: &DatabaseConnection,
    id: i32,
    quantity: i32,
    quantity_allocated: i32,
) -> Result<Option<InventoryModel>, DbErr> {
    let row = Inventory::find_by_id(id).one(db).await?;

    if let Some(row) = row {
        let mut active: ActiveModel = row.into();
        active.quantity = ActiveValue::Set(quantity);
        active.quantity_allocated = ActiveValue::Set(quantity_allocated);
        active.updated_at = ActiveValue::Set(Utc::now().naive_utc());
        let updated = active.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/// Deletes an inventory row from the database.
pub async fn delete_inventory(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Inventory::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}