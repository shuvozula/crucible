use crate::models::vendors::{ActiveModel, Entity as Vendor, Model as VendorModel, Column};
use sea_orm::*;

/// Retrieves all vendors from the database, ordered by vendor name.
pub async fn get_all_vendors(db: &DatabaseConnection) -> Result<Vec<VendorModel>, DbErr> {
    Vendor::find()
        .order_by(Column::VendorName, Order::Asc)
        .all(db)
        .await
}

/// Retrieves a vendor by ID from the database.
pub async fn get_vendor_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<VendorModel>, DbErr> {
    Vendor::find_by_id(id).one(db).await
}

/// Creates a new vendor in the database.
pub async fn create_vendor(db: &DatabaseConnection, data: &ActiveModel) -> Result<VendorModel, DbErr> {
    data.clone().insert(db).await
}

/// Updates an existing vendor in the database.
pub async fn update_vendor(db: &DatabaseConnection, id: i32, vendor_data: &ActiveModel) -> Result<Option<VendorModel>, DbErr> {
    let vendor = Vendor::find_by_id(id).one(db).await?;

    if let Some(vendor) = vendor {
        let mut active: ActiveModel = vendor.into();
        active.id = ActiveValue::Set(id);
        active.vendor_name = vendor_data.vendor_name.clone();
        active.description = vendor_data.description.clone();
        active.approved_vendor = vendor_data.approved_vendor.clone();
        active.website_url = vendor_data.website_url.clone();
        let updated = active.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/// Deletes a vendor from the database.
pub async fn delete_vendor(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Vendor::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
