use crate::models::assets::{Entity as Asset, Model as AssetModel};
use crate::models::inventory_items::{ActiveModel, Column, Entity as InventoryItem, Model as InventoryItemModel};
use sea_orm::*;

/// A lot record with the asset it belongs to joined in by the database, so the
/// API never has to fold the whole `assets` table into a map to label a page of
/// rows. `Option`: a lot whose asset row is gone still renders, unnamed.
pub type ItemWithAsset = (InventoryItemModel, Option<AssetModel>);

/// Retrieves every lot record with its asset joined in, ordered by the asset.
pub async fn get_all_inventory_items(db: &DatabaseConnection) -> Result<Vec<ItemWithAsset>, DbErr> {
    InventoryItem::find()
        .find_also_related(Asset)
        .order_by(Column::AssetId, Order::Asc)
        .all(db)
        .await
}

/// Retrieves a lot record by ID from the database, with its asset joined in.
pub async fn get_inventory_item_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<ItemWithAsset>, DbErr> {
    InventoryItem::find_by_id(id).find_also_related(Asset).one(db).await
}

/// Every lot record for one asset — the physical stock behind its aggregate row.
pub async fn find_inventory_items_for_asset(db: &DatabaseConnection, asset_id: i32) -> Result<Vec<InventoryItemModel>, DbErr> {
    InventoryItem::find()
        .filter(Column::AssetId.eq(asset_id))
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/// Every lot record sitting in one cage lot — many may share one now that
/// `m20261214_024` dropped the single-assignment index. Backs
/// `GET /api/inventory-lots/{id}/items`, with each record's asset joined in.
pub async fn find_inventory_items_for_lot(db: &DatabaseConnection, lot_id: i32) -> Result<Vec<ItemWithAsset>, DbErr> {
    InventoryItem::find()
        .find_also_related(Asset)
        .filter(Column::InventoryLotId.eq(lot_id))
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/// Finds the lot carrying `serial_number`, if one is recorded.
///
/// Backs the 422 that stops two rows claiming one serial: the partial unique
/// index would otherwise reject the insert with a raw Postgres violation string.
pub async fn find_inventory_item_by_serial(db: &DatabaseConnection, serial_number: &str) -> Result<Option<InventoryItemModel>, DbErr> {
    InventoryItem::find()
        .filter(Column::SerialNumber.eq(serial_number))
        .one(db)
        .await
}

/// Creates a lot record in the database.
pub async fn create_inventory_item(db: &DatabaseConnection, data: &ActiveModel) -> Result<InventoryItemModel, DbErr> {
    data.clone().insert(db).await
}

/// Updates a lot record in place.
///
/// The caller converts the stored row into an `ActiveModel` and sets only what
/// changed — SeaORM skips `NotSet` fields, so an untouched column is left
/// alone. The caller must have confirmed the row exists first: SeaORM's
/// `update` answers `Ok` even when no row carries the id, so "not found" is a
/// 404 the handler decides and cannot be reported from here.
pub async fn update_inventory_item(db: &DatabaseConnection, data: &ActiveModel) -> Result<InventoryItemModel, DbErr> {
    data.clone().update(db).await
}

/// Deletes a lot record from the database.
pub async fn delete_inventory_item(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = InventoryItem::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}