use crate::models::assets::{ActiveModel, Entity as Asset, Model as AssetModel, Column};
use sea_orm::*;

/**
Retrieves all assets from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<AssetModel>>` - Vector of all assets or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_assets(db: &DatabaseConnection) -> Result<Vec<AssetModel>, DbErr> {
    Asset::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves an asset by ID from the database

# Args
* `db` - Database connection
* `id` - Asset ID to retrieve

# Returns
* `Result<Option<AssetModel>>` - Asset if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_asset_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<AssetModel>, DbErr> {
    Asset::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new asset in the database

# Args
* `db` - Database connection
* `asset_data` - Data for creating a new asset

# Returns
* `Result<AssetModel>` - The created asset or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_asset(db: &DatabaseConnection, asset_data: &ActiveModel) -> Result<AssetModel, DbErr> {
    asset_data.clone().insert(db).await
}

/**
Updates an existing asset in the database

# Args
* `db` - Database connection
* `id` - Asset ID to update
* `asset_data` - Data for updating the asset

# Returns
* `Result<Option<AssetModel>>` - Updated asset if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_asset(db: &DatabaseConnection, id: i32, asset_data: &ActiveModel) -> Result<Option<AssetModel>, DbErr> {
    let asset = Asset::find_by_id(id).one(db).await?;

    if let Some(asset) = asset {
        // Update the existing asset
        let mut asset_model: ActiveModel = asset.into();

        // Check if the incoming fields are wrapped in `ActiveValue::Set`
        if let ActiveValue::Set(asset_code) = &asset_data.asset_code {
            asset_model.asset_code = ActiveValue::Set(asset_code.clone());
        }
        if let ActiveValue::Set(name) = &asset_data.name {
            asset_model.name = ActiveValue::Set(name.clone());
        }
        if let ActiveValue::Set(product_id) = &asset_data.product_id {
            asset_model.product_id = ActiveValue::Set(*product_id);
        }
        if let ActiveValue::Set(description) = &asset_data.description {
            asset_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(category) = &asset_data.category {
            asset_model.category = ActiveValue::Set(category.clone());
        }
        if let ActiveValue::Set(unit_of_measure_id) = &asset_data.unit_of_measure_id {
            asset_model.unit_of_measure_id = ActiveValue::Set(*unit_of_measure_id);
        }
        if let ActiveValue::Set(weight) = &asset_data.weight {
            asset_model.weight = ActiveValue::Set(*weight);
        }
        if let ActiveValue::Set(dimensions) = &asset_data.dimensions {
            asset_model.dimensions = ActiveValue::Set(dimensions.clone());
        }
        if let ActiveValue::Set(status) = &asset_data.status {
            asset_model.status = ActiveValue::Set(status.clone());
        }
        if let ActiveValue::Set(procurement_type) = &asset_data.procurement_type {
            asset_model.procurement_type = ActiveValue::Set(procurement_type.clone());
        }
        if let ActiveValue::Set(vendor_id) = &asset_data.vendor_id {
            asset_model.vendor_id = ActiveValue::Set(*vendor_id);
        }
        if let ActiveValue::Set(version_id) = &asset_data.version_id {
            asset_model.version_id = ActiveValue::Set(*version_id);
        }
        if let ActiveValue::Set(cad_drawing) = &asset_data.cad_drawing {
            asset_model.cad_drawing = ActiveValue::Set(cad_drawing.clone());
        }
        if let ActiveValue::Set(cad_drawing_filename) = &asset_data.cad_drawing_filename {
            asset_model.cad_drawing_filename = ActiveValue::Set(cad_drawing_filename.clone());
        }
        if let ActiveValue::Set(unit_cost) = &asset_data.unit_cost {
            asset_model.unit_cost = ActiveValue::Set(*unit_cost);
        }
        if let ActiveValue::Set(product_url) = &asset_data.product_url {
            asset_model.product_url = ActiveValue::Set(product_url.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        asset_model.updated_at = ActiveValue::Set(now);

        let updated = asset_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Retrieves the CAD drawing blob stored on an asset

Used by `GET /api/assets/{id}/drawing` so the binary never travels inside the
regular JSON asset responses.

# Args
* `db` - Database connection
* `id` - Asset ID whose drawing to fetch

# Returns
* `Result<Option<(Vec<u8>, String)>>` - The drawing bytes and a filename
  (the stored filename, or a generated fallback), None if the asset or the
  drawing does not exist, or a database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_asset_drawing(db: &DatabaseConnection, id: i32) -> Result<Option<(Vec<u8>, String)>, DbErr> {
    let asset = Asset::find_by_id(id).one(db).await?;
    Ok(asset.and_then(|a| {
        a.cad_drawing.map(|bytes| {
            let filename = a
                .cad_drawing_filename
                .clone()
                .unwrap_or_else(|| format!("{}.cad-drawing", a.asset_code));
            (bytes, filename)
        })
    }))
}

/**
Deletes an asset from the database

# Args
* `db` - Database connection
* `id` - Asset ID to delete

# Returns
* `Result<bool>` - True if asset was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_asset(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Asset::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
