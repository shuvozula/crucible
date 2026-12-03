use crate::models::asset_versions::{ActiveModel, Entity as AssetVersion, Model as AssetVersionModel, Column};
use sea_orm::*;

/// Retrieves all asset versions from the database, ordered by version string.
pub async fn get_all_asset_versions(db: &DatabaseConnection) -> Result<Vec<AssetVersionModel>, DbErr> {
    AssetVersion::find()
        .order_by(Column::VersionString, sea_orm::Order::Asc)
        .all(db)
        .await
}

/// Retrieves an asset version by ID from the database.
pub async fn get_asset_version_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<AssetVersionModel>, DbErr> {
    AssetVersion::find_by_id(id).one(db).await
}

/// Retrieves unique format types from the asset versions table.
pub async fn get_unique_format_types(db: &DatabaseConnection) -> Result<Vec<String>, DbErr> {
    let types: Vec<String> = AssetVersion::find()
        .column(Column::FormatType)
        .distinct()
        .order_by(Column::FormatType, sea_orm::Order::Asc)
        .all(db)
        .await?
        .into_iter()
        .map(|v| v.format_type)
        .collect();
    Ok(types)
}

/// Creates a new asset version in the database.
pub async fn create_asset_version(db: &DatabaseConnection, data: &ActiveModel) -> Result<AssetVersionModel, DbErr> {
    data.clone().insert(db).await
}
