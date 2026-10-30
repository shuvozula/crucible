use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{User, CreateUser, UpdateUser};
use sqlx::PgPool;

/// Configures the user API routes
///
/// # Args
/// * `cfg` - A mutable reference to the ServiceConfig to register routes
///
/// # Returns
/// * `()` - Void return type, modifies cfg in place
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/users", web::get().to(get_users))
        .route("/users", web::post().to(create_user))
        .route("/users/{id}", web::get().to(get_user_by_id))
        .route("/users/{id}", web::put().to(update_user))
        .route("/users/{id}", web::delete().to(delete_user));
}

/// Retrieves all users from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of users or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_users(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::users_service::get_all_users(&pool).await {
        Ok(users) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": users
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch users: {}", e)
        })))
    }
}

/// Retrieves a user by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the user ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with user data or error
///
/// # Errors
/// * Returns 404 Not Found if user doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_user_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::users_service::get_user_by_id(&pool, *id).await {
        Ok(Some(user)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": user
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "User not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch user: {}", e)
        })))
    }
}

/// Creates a new user in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `user_data` - JSON payload containing user creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created user or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_user(
    pool: web::Data<PgPool>,
    user_data: web::Json<CreateUser>
) -> Result<HttpResponse> {
    match crate::services::users_service::create_user(&pool, &user_data).await {
        Ok(user) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": user
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create user: {}", e)
        })))
    }
}

/// Updates an existing user in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the user ID
/// * `user_data` - JSON payload containing user update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated user or error
///
/// # Errors
/// * Returns 404 Not Found if user doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_user(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    user_data: web::Json<UpdateUser>
) -> Result<HttpResponse> {
    match crate::services::users_service::update_user(&pool, *id, &user_data).await {
        Ok(Some(user)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": user
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "User not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update user: {}", e)
        })))
    }
}

/// Deletes a user from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the user ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if user doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_user(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::users_service::delete_user(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "User deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "User not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete user: {}", e)
        })))
    }
}