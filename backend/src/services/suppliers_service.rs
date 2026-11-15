use crate::models::suppliers::{ActiveModel, Column, Entity as Supplier, Model as SupplierModel};
use sea_orm::*;

/**
Retrieves all suppliers from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<SupplierModel>>` - Vector of all suppliers or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_suppliers(db: &DatabaseConnection) -> Result<Vec<SupplierModel>, DbErr> {
    Supplier::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a supplier by ID from the database

# Args
* `db` - Database connection
* `id` - Supplier ID to retrieve

# Returns
* `Result<Option<SupplierModel>>` - Supplier if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_supplier_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<SupplierModel>, DbErr> {
    Supplier::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new supplier in the database

# Args
* `db` - Database connection
* `supplier_data` - Data for creating a new supplier

# Returns
* `Result<SupplierModel>` - The created supplier or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_supplier(db: &DatabaseConnection, supplier_data: &ActiveModel) -> Result<SupplierModel, DbErr> {
    supplier_data.clone().insert(db).await
}

/**
Updates an existing supplier in the database

# Args
* `db` - Database connection
* `id` - Supplier ID to update
* `supplier_data` - Data for updating the supplier

# Returns
* `Result<Option<SupplierModel>>` - Updated supplier if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_supplier(db: &DatabaseConnection, id: i32, supplier_data: &ActiveModel) -> Result<Option<SupplierModel>, DbErr> {
    let supplier = Supplier::find_by_id(id).one(db).await?;

    if let Some(supplier) = supplier {
        let mut supplier_model: ActiveModel = supplier.into();

        if let ActiveValue::Set(name) = &supplier_data.name {
            supplier_model.name = ActiveValue::Set(name.clone());
        }
        if let ActiveValue::Set(contact_person) = &supplier_data.contact_person {
            supplier_model.contact_person = ActiveValue::Set(contact_person.clone());
        }
        if let ActiveValue::Set(email) = &supplier_data.email {
            supplier_model.email = ActiveValue::Set(email.clone());
        }
        if let ActiveValue::Set(phone) = &supplier_data.phone {
            supplier_model.phone = ActiveValue::Set(phone.clone());
        }
        if let ActiveValue::Set(address) = &supplier_data.address {
            supplier_model.address = ActiveValue::Set(address.clone());
        }
        if let ActiveValue::Set(city) = &supplier_data.city {
            supplier_model.city = ActiveValue::Set(city.clone());
        }
        if let ActiveValue::Set(state) = &supplier_data.state {
            supplier_model.state = ActiveValue::Set(state.clone());
        }
        if let ActiveValue::Set(zip_code) = &supplier_data.zip_code {
            supplier_model.zip_code = ActiveValue::Set(zip_code.clone());
        }
        if let ActiveValue::Set(country) = &supplier_data.country {
            supplier_model.country = ActiveValue::Set(country.clone());
        }
        if let ActiveValue::Set(status) = &supplier_data.status {
            supplier_model.status = ActiveValue::Set(status.clone());
        }

        let now = chrono::Utc::now().naive_utc();
        supplier_model.updated_at = ActiveValue::Set(now);

        let updated = supplier_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes a supplier from the database

# Args
* `db` - Database connection
* `id` - Supplier ID to delete

# Returns
* `Result<bool>` - True if supplier was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_supplier(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Supplier::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
