use crate::models::users::{ActiveModel, Entity as User, Model as UserModel, Column};
use sea_orm::*;

/**
Retrieves all users from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<UserModel>>` - Vector of all users or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_users(db: &DatabaseConnection) -> Result<Vec<UserModel>, DbErr> {
    User::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves a user by ID from the database

# Args
* `db` - Database connection
* `id` - User ID to retrieve

# Returns
* `Result<Option<UserModel>>` - User if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_user_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<UserModel>, DbErr> {
    User::find_by_id(id)
        .one(db)
        .await
}

/**
Creates a new user in the database

# Args
* `db` - Database connection
* `user_data` - Data for creating a new user

# Returns
* `Result<UserModel>` - The created user or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_user(db: &DatabaseConnection, user_data: &ActiveModel) -> Result<UserModel, DbErr> {
    user_data.clone().insert(db).await
}

/**
Updates an existing user in the database

# Args
* `db` - Database connection
* `id` - User ID to update
* `user_data` - Data for updating the user

# Returns
* `Result<Option<UserModel>>` - Updated user if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_user(db: &DatabaseConnection, id: i32, user_data: &ActiveModel) -> Result<Option<UserModel>, DbErr> {
    let user = User::find_by_id(id).one(db).await?;

    if let Some(user) = user {
        // Update the existing user
        let mut user_model: ActiveModel = user.into();

        // Copy values from user_data to user_model
        if let ActiveValue::Set(username) = &user_data.username {
            user_model.username = ActiveValue::Set(username.clone());
        }
        if let ActiveValue::Set(email) = &user_data.email {
            user_model.email = ActiveValue::Set(email.clone());
        }
        if let ActiveValue::Set(password_hash) = &user_data.password_hash {
            user_model.password_hash = ActiveValue::Set(password_hash.clone());
        }
        if let ActiveValue::Set(first_name) = &user_data.first_name {
            user_model.first_name = ActiveValue::Set(first_name.clone());
        }
        if let ActiveValue::Set(last_name) = &user_data.last_name {
            user_model.last_name = ActiveValue::Set(last_name.clone());
        }
        if let ActiveValue::Set(role) = &user_data.role {
            user_model.role = ActiveValue::Set(role.clone());
        }
        if let ActiveValue::Set(department) = &user_data.department {
            user_model.department = ActiveValue::Set(department.clone());
        }
        if let ActiveValue::Set(is_active) = &user_data.is_active {
            user_model.is_active = ActiveValue::Set(*is_active);
        }
        let now = chrono::Utc::now().naive_utc();
        user_model.updated_at = ActiveValue::Set(now);

        let updated_user = user_model.update(db).await;
        match updated_user {
            Ok(user) => Ok(Some(user)),
            Err(e) => Err(e),
        }
    } else {
        Ok(None)
    }
}

/**
Deletes a user from the database

# Args
* `db` - Database connection
* `id` - User ID to delete

# Returns
* `Result<bool>` - True if user was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_user(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = User::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}
