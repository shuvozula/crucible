use crate::models::xboms::{ActiveModel, Entity as Xbom, Model as XbomModel, Column};
use sea_orm::*;

/**
Retrieves all XBOMs from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<XbomModel>>` - Vector of all XBOMs or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_xboms(db: &DatabaseConnection) -> Result<Vec<XbomModel>, DbErr> {
    Xbom::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves an XBOM by ID from the database

# Args
* `db` - Database connection
* `id` - XBOM ID to retrieve

# Returns
* `Result<Option<XbomModel>>` - XBOM if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_xbom_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<XbomModel>, DbErr> {
    Xbom::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new XBOM in the database

# Args
* `db` - Database connection
* `xbom_data` - Data for creating a new XBOM

# Returns
* `Result<XbomModel>` - The created XBOM or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_xbom(db: &DatabaseConnection, xbom_data: &ActiveModel) -> Result<XbomModel, DbErr> {
    xbom_data.clone().insert(db).await
}

/**
Updates an existing XBOM in the database

# Args
* `db` - Database connection
* `id` - XBOM ID to update
* `xbom_data` - Data for updating the XBOM

# Returns
* `Result<Option<XbomModel>>` - Updated XBOM if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_xbom(db: &DatabaseConnection, id: i32, xbom_data: &ActiveModel) -> Result<Option<XbomModel>, DbErr> {
    let xbom = Xbom::find_by_id(id).one(db).await?;

    if let Some(xbom) = xbom {
        // Update the existing XBOM
        let mut xbom_model: ActiveModel = xbom.into();

        // Copy values from xbom_data to xbom_model
        if let ActiveValue::Set(asset_id) = &xbom_data.asset_id {
            xbom_model.asset_id = ActiveValue::Set(asset_id.clone());
        }
        if let ActiveValue::Set(product_id) = &xbom_data.product_id {
            xbom_model.product_id = ActiveValue::Set(product_id.clone());
        }
        if let ActiveValue::Set(version) = &xbom_data.version {
            xbom_model.version = ActiveValue::Set(version.clone());
        }
        if let ActiveValue::Set(description) = &xbom_data.description {
            xbom_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(effective_date) = &xbom_data.effective_date {
            xbom_model.effective_date = ActiveValue::Set(effective_date.clone());
        }
        if let ActiveValue::Set(status) = &xbom_data.status {
            xbom_model.status = ActiveValue::Set(status.clone());
        }

        let now = chrono::Utc::now().naive_utc();
        xbom_model.updated_at = ActiveValue::Set(now);

        let updated = xbom_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes an XBOM from the database

# Args
* `db` - Database connection
* `id` - XBOM ID to delete

# Returns
* `Result<bool>` - True if XBOM was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_xbom(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Xbom::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
