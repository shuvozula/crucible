use crate::models::supplier::{ActiveModel, Entity as Supplier, Model as SupplierModel, Column};
use sea_orm::*;
use sea_orm::entity::prelude::*;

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
    supplier_data.save(db).await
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
        // Update the existing supplier
        let mut supplier_model: ActiveModel = supplier.into();

        // Copy values from supplier_data to supplier_model
        if let Some(name) = &supplier_data.name {
            supplier_model.name = name.clone().into();
        }
        if let Some(contact_person) = &supplier_data.contact_person {
            supplier_model.contact_person = contact_person.clone().into();
        }
        if let Some(email) = &supplier_data.email {
            supplier_model.email = email.clone().into();
        }
        if let Some(phone) = &supplier_data.phone {
            supplier_model.phone = phone.clone().into();
        }
        if let Some(address) = &supplier_data.address {
            supplier_model.address = address.clone().into();
        }
        if let Some(city) = &supplier_data.city {
            supplier_model.city = city.clone().into();
        }
        if let Some(state) = &supplier_data.state {
            supplier_model.state = state.clone().into();
        }
        if let Some(zip_code) = &supplier_data.zip_code {
            supplier_model.zip_code = zip_code.clone().into();
        }
        if let Some(country) = &supplier_data.country {
            supplier_model.country = country.clone().into();
        }
        if let Some(status) = &supplier_data.status {
            supplier_model.status = status.clone().into();
        }

        supplier_model.update(db).await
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
