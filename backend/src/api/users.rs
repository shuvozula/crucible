use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/users", web::get().to(get_users))
        .route("/users/{id}", web::get().to(get_user_by_id))
        .route("/users", web::post().to(create_user))
        .route("/users/{id}", web::put().to(update_user))
        .route("/users/{id}", web::delete().to(delete_user))
        .route("/api/users", web::get().to(get_users))
        .route("/api/users/{id}", web::get().to(get_user_by_id));
}

async fn get_users(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::users_service::get_all_users(&db).await {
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

async fn get_user_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::users_service::get_user_by_id(&db, *path).await {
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

async fn create_user(_db: web::Data<DatabaseConnection>, _body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    Ok(HttpResponse::MethodNotAllowed().json(json!({"status": "error", "message": "POST not supported yet"})))
}
async fn update_user(_db: web::Data<DatabaseConnection>, _path: web::Path<i32>, _body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    Ok(HttpResponse::MethodNotAllowed().json(json!({"status": "error", "message": "PUT not supported yet"})))
}
async fn delete_user(_db: web::Data<DatabaseConnection>, _path: web::Path<i32>) -> Result<HttpResponse> {
    Ok(HttpResponse::MethodNotAllowed().json(json!({"status": "error", "message": "DELETE not supported yet"})))
}
