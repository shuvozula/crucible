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
Retrieves the XBOMs no asset has claimed yet.

A BOM with `asset_id` set belongs to that asset alone — `uq_xboms_asset_id`
makes that a schema fact. This is the pool every "attach a BOM" picker offers.

# Args
* `db` - Database connection

# Returns
* `Result<Vec<XbomModel>>` - Vector of unclaimed XBOMs or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_available_xboms(db: &DatabaseConnection) -> Result<Vec<XbomModel>, DbErr> {
    Xbom::find()
        .filter(Column::AssetId.is_null())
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
Counts the BOMs whose subject asset is `asset_id`.

Used to decide whether an asset may leave the Draft/Design stage — an asset
past design must be the subject of at least one BOM.

# Args
* `db` - Database connection
* `asset_id` - Asset id to check

# Returns
* `Result<u64>` - Number of XBOMs linked to this asset, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn count_xboms_for_asset(db: &DatabaseConnection, asset_id: i32) -> Result<u64, DbErr> {
    Xbom::find()
        .filter(Column::AssetId.eq(asset_id))
        .count(db)
        .await
}

/**
Finds the single BOM that owns `asset_id`, if any.

Backs the 422 that stops one asset's BOM being handed to another: an asset may
own at most one BOM, so claiming an asset that already answers to one is a
conflict rather than a reassignment.

# Args
* `db` - Database connection
* `asset_id` - Asset id to look up

# Returns
* `Result<Option<XbomModel>>` - The owning XBOM, None if the asset is unclaimed, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn find_xbom_for_asset(db: &DatabaseConnection, asset_id: i32) -> Result<Option<XbomModel>, DbErr> {
    Xbom::find()
        .filter(Column::AssetId.eq(asset_id))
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
        if let ActiveValue::Set(name) = &xbom_data.name {
            xbom_model.name = ActiveValue::Set(name.clone());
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
