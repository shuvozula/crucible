use crate::models::inventory_lots::{ActiveModel, Column, Entity as InventoryLot, Model as InventoryLotModel};
use sea_orm::*;

/// Retrieves every cage lot, ordered by the cage it lives in.
pub async fn get_all_inventory_lots(db: &DatabaseConnection) -> Result<Vec<InventoryLotModel>, DbErr> {
    InventoryLot::find()
        .order_by(Column::CageId, Order::Asc)
        .all(db)
        .await
}

/// Retrieves a cage lot by ID from the database.
pub async fn get_inventory_lot_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<InventoryLotModel>, DbErr> {
    InventoryLot::find_by_id(id).one(db).await
}

/// Finds the cage lot carrying `lot_number` inside one cage, if it exists.
///
/// Backs the 422 that stops two catalog entries claiming one (cage, number)
/// pair — the same readable-answer argument `find_inventory_item_by_serial`
/// makes for serials.
pub async fn find_inventory_lot_by_cage(db: &DatabaseConnection, cage_id: i32, lot_number: &str) -> Result<Option<InventoryLotModel>, DbErr> {
    InventoryLot::find()
        .filter(Column::CageId.eq(cage_id))
        .filter(Column::LotNumber.eq(lot_number))
        .one(db)
        .await
}

/// Finds the lot record assigned to a cage lot, if one is.
///
/// Backs the single-assignment 422: one cage lot belongs to at most one lot
/// record, and the partial unique index would otherwise surface as a raw
/// violation string in a 500.
pub async fn find_inventory_item_by_lot(db: &DatabaseConnection, lot_id: i32) -> Result<Option<crate::models::inventory_items::Model>, DbErr> {
    crate::models::inventory_items::Entity::find()
        .filter(crate::models::inventory_items::Column::InventoryLotId.eq(lot_id))
        .one(db)
        .await
}

/// Creates a cage lot in the database.
pub async fn create_inventory_lot(db: &DatabaseConnection, data: &ActiveModel) -> Result<InventoryLotModel, DbErr> {
    data.clone().insert(db).await
}

/// Updates a cage lot in place — including moving it between cages.
pub async fn update_inventory_lot(db: &DatabaseConnection, data: &ActiveModel) -> Result<InventoryLotModel, DbErr> {
    data.clone().update(db).await
}

/// Deletes a cage lot from the database. An assigned lot record keeps its
/// stock; the assignment nulls out.
pub async fn delete_inventory_lot(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = InventoryLot::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
