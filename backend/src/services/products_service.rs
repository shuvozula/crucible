use crate::models::products::{ActiveModel, Column, Entity as Product, Model as ProductModel};
use sea_orm::*;

pub async fn get_all_products(db: &DatabaseConnection) -> Result<Vec<ProductModel>, DbErr> {
    Product::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/// Retrieves a product by ID from the database
///
/// # Args
/// * `db` - Database connection
/// * `id` - Product ID to retrieve
///
/// # Returns
/// * `Result<Option<ProductModel>>` - Product if found, None if not found, or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn get_product_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<ProductModel>, DbErr> {
    Product::find_by_id(id)
        .one(db)
        .await
}

/// Creates a new product in the database
///
/// # Args
/// * `db` - Database connection
/// * `product_data` - Data for creating a new product
///
/// # Returns
/// * `Result<ProductModel>` - The created product or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn create_product(db: &DatabaseConnection, product_data: &ActiveModel) -> Result<ProductModel, DbErr> {
    product_data.clone().insert(db).await
}

/// Updates an existing product in the database
///
/// # Args
/// * `db` - Database connection
/// * `id` - Product ID to update
/// * `product_data` - Data for updating the product
///
/// # Returns
/// * `Result<Option<ProductModel>>` - Updated product if found, None if not found, or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn update_product(db: &DatabaseConnection, id: i32, product_data: &ActiveModel) -> Result<Option<ProductModel>, DbErr> {
    let product = Product::find_by_id(id).one(db).await?;

    if let Some(product) = product {
        let mut product_model: ActiveModel = product.into();

        if let ActiveValue::Set(name) = &product_data.name {
            product_model.name = ActiveValue::Set(name.clone());
        }
        if let ActiveValue::Set(description) = &product_data.description {
            product_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(product_code) = &product_data.product_code {
            product_model.product_code = ActiveValue::Set(product_code.clone());
        }
        if let ActiveValue::Set(category) = &product_data.category {
            product_model.category = ActiveValue::Set(category.clone());
        }
        if let ActiveValue::Set(status) = &product_data.status {
            product_model.status = ActiveValue::Set(status.clone());
        }
        if let ActiveValue::Set(created_by) = &product_data.created_by {
            product_model.created_by = ActiveValue::Set(*created_by);
        }
        if let ActiveValue::Set(modified_by) = &product_data.modified_by {
            product_model.modified_by = ActiveValue::Set(*modified_by);
        }

        let now = chrono::Utc::now().naive_utc();
        product_model.updated_at = ActiveValue::Set(now);

        let updated = product_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/// Deletes a product from the database
///
/// # Args
/// * `db` - Database connection
/// * `id` - Product ID to delete
///
/// # Returns
/// * `Result<bool>` - True if product was deleted, false if not found, or database error
///
/// # Errors
/// * Returns DbErr if database query fails
pub async fn delete_product(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Product::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
