use crate::models::unit_of_measures::{ActiveModel, Column, Entity as UnitOfMeasure, Model as UnitOfMeasureModel};
use sea_orm::*;

/**
Retrieves all units of measure from the database, ordered by code.

# Args
* `db` - Database connection

# Returns
* `Result<Vec<UnitOfMeasureModel>>` - Vector of all UOMs or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_uoms(db: &DatabaseConnection) -> Result<Vec<UnitOfMeasureModel>, DbErr> {
    UnitOfMeasure::find()
        .order_by(Column::Code, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a unit of measure by ID from the database.

# Args
* `db` - Database connection
* `id` - UOM ID to retrieve

# Returns
* `Result<Option<UnitOfMeasureModel>>` - UOM if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_uom_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<UnitOfMeasureModel>, DbErr> {
    UnitOfMeasure::find_by_id(id).one(db).await
}

/**
Creates a new unit of measure in the database.

# Args
* `db` - Database connection
* `uom_data` - ActiveModel with code, name, and optional description

# Returns
* `Result<UnitOfMeasureModel>` - The created UOM or database error

# Errors
* Returns DbErr if database query fails (e.g., unique constraint violation)
*/
/// Creates a new unit of measure in the database, handling unique constraint violations.
///
/// # Args
/// * `db` - Database connection
/// * `uom_data` - ActiveModel with code, name, and optional description
///
/// # Returns
/// * `Result<UnitOfMeasureModel>` - The created UOM or a RecordNotInsertable error
///
/// # Errors
/// * Returns DbErr::RecordNotInsertable if (code, name) pair already exists
/// * Returns DbErr for any other database error
pub async fn create_uom(db: &DatabaseConnection, uom_data: &ActiveModel) -> Result<UnitOfMeasureModel, DbErr> {
    match uom_data.clone().insert(db).await {
        Ok(uom) => Ok(uom),
        Err(e) => {
            let err_str = format!("{:?}", e);
            if err_str.contains("unique") || err_str.contains("UNIQUE") {
                Err(DbErr::RecordNotInserted)
            } else {
                Err(e)
            }
        }
    }
}

/**
Updates an existing unit of measure in the database.

# Args
* `db` - Database connection
* `id` - UOM ID to update
* `_uom_data` - Data for updating the UOM

# Returns
* `Result<Option<UnitOfMeasureModel>>` - Updated UOM if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_uom(_db: &DatabaseConnection, _id: i32, _uom_data: &ActiveModel) -> Result<Option<UnitOfMeasureModel>, DbErr> {
    Err(DbErr::Query(RuntimeErr::Internal("Operation not yet implemented — UOM write support is planned for a future session".to_string())))
}

/**
Deletes a unit of measure from the database.

# Args
* `db` - Database connection
* `id` - UOM ID to delete

# Returns
* `Result<bool>` - True if UOM was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_uom(_db: &DatabaseConnection, _id: i32) -> Result<bool, DbErr> {
    Err(DbErr::Query(RuntimeErr::Internal("Operation not yet implemented — UOM write support is planned for a future session".to_string())))
}
