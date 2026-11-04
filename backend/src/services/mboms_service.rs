use crate::models::mboms::{ActiveModel, Entity as Mbom, Model as MbomModel, Column};
use sea_orm::*;

/**
Retrieves all MBOMs from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<MbomModel>>` - Vector of all MBOMs or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_mboms(db: &DatabaseConnection) -> Result<Vec<MbomModel>, DbErr> {
    Mbom::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves an MBOM by ID from the database

# Args
* `db` - Database connection
* `id` - MBOM ID to retrieve

# Returns
* `Result<Option<MbomModel>>` - MBOM if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_mbom_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<MbomModel>, DbErr> {
    Mbom::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new MBOM in the database

# Args
* `db` - Database connection
* `mbom_data` - Data for creating a new MBOM

# Returns
* `Result<MbomModel>` - The created MBOM or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_mbom(db: &DatabaseConnection, mbom_data: &ActiveModel) -> Result<MbomModel, DbErr> {
    mbom_data.clone().insert(db).await
}

/**
Updates an existing MBOM in the database

# Args
* `db` - Database connection
* `id` - MBOM ID to update
* `mbom_data` - Data for updating the MBOM

# Returns
* `Result<Option<MbomModel>>` - Updated MBOM if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_mbom(db: &DatabaseConnection, id: i32, mbom_data: &ActiveModel) -> Result<Option<MbomModel>, DbErr> {
    let mbom = Mbom::find_by_id(id).one(db).await?;

    if let Some(mbom) = mbom {
        // Update the existing MBOM
        let mut mbom_model: ActiveModel = mbom.into();

        // Copy values from mbom_data to mbom_model
        if let ActiveValue::Set(asset_id) = &mbom_data.asset_id {
            mbom_model.asset_id = ActiveValue::Set(asset_id.clone());
        }
        if let ActiveValue::Set(product_id) = &mbom_data.product_id {
            mbom_model.product_id = ActiveValue::Set(product_id.clone());
        }
        if let ActiveValue::Set(version) = &mbom_data.version {
            mbom_model.version = ActiveValue::Set(version.clone());
        }
        if let ActiveValue::Set(description) = &mbom_data.description {
            mbom_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(effective_date) = &mbom_data.effective_date {
            mbom_model.effective_date = ActiveValue::Set(effective_date.clone());
        }
        if let ActiveValue::Set(status) = &mbom_data.status {
            mbom_model.status = ActiveValue::Set(status.clone());
        }

        let now = chrono::Utc::now().naive_utc();
        mbom_model.updated_at = ActiveValue::Set(now);

        let updated = mbom_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes an MBOM from the database

# Args
* `db` - Database connection
* `id` - MBOM ID to delete

# Returns
* `Result<bool>` - True if MBOM was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_mbom(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Mbom::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
