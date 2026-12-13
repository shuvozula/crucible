use crate::models::cages::{ActiveModel, Column, Entity as Cage, Model as CageModel};
use sea_orm::*;

/// Retrieves every cage, ordered by its shelf label.
pub async fn get_all_cages(db: &DatabaseConnection) -> Result<Vec<CageModel>, DbErr> {
    Cage::find().order_by(Column::Code, Order::Asc).all(db).await
}

/// Retrieves a cage by ID from the database.
pub async fn get_cage_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<CageModel>, DbErr> {
    Cage::find_by_id(id).one(db).await
}

/// Finds the cage carrying `code`, if one exists.
///
/// Backs the 422 that stops two cages claiming one code: `uq_cages_code`
/// would otherwise reject the insert with a raw Postgres violation string.
pub async fn find_cage_by_code(db: &DatabaseConnection, code: &str) -> Result<Option<CageModel>, DbErr> {
    Cage::find().filter(Column::Code.eq(code)).one(db).await
}

/// Creates a cage in the database.
pub async fn create_cage(db: &DatabaseConnection, data: &ActiveModel) -> Result<CageModel, DbErr> {
    data.clone().insert(db).await
}

/// Updates a cage in place.
///
/// Same contract as `update_inventory_item`: the caller converts the stored
/// row into an `ActiveModel`, sets only what changed, and has confirmed the
/// row exists first — SeaORM's `update` answers `Ok` even when no row carries
/// the id, so "not found" is a 404 the handler decides.
pub async fn update_cage(db: &DatabaseConnection, data: &ActiveModel) -> Result<CageModel, DbErr> {
    data.clone().update(db).await
}

/// Deletes a cage from the database. Its lots cascade
/// (`fk_inventory_lots_cage_id`); lot records keep their stock and null their
/// assignment (`fk_inventory_items_inventory_lot_id` is SET NULL).
pub async fn delete_cage(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Cage::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
