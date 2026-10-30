use actix_web::{middleware::Logger, web, App, HttpResponse, HttpServer, Result, HttpServer};
use serde::Serialize;
use sqlx::PgPool;
use std::env;

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    message: String,
    version: &'static str,
}

#[derive(Serialize)]
struct IndexResponse {
    status: String,
    message: String,
    version: &'static str,
}

pub async fn health_check() -> Result<HttpResponse> {
    let response = HealthResponse {
        status: "healthy".to_string(),
        message: "Crucible Manufacturing Execution System API".to_string(),
        version: "1.0.0",
    };
    Ok(HttpResponse::Ok().json(response))
}

pub async fn index() -> Result<HttpResponse> {
    let response = IndexResponse {
        status: "running".to_string(),
        message: "Welcome to Crucible Manufacturing Execution System API".to_string(),
        version: "1.0.0",
    };
    Ok(HttpResponse::Ok().json(response))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health_check))
        .route("/", web::get().to(index))
        .configure(api::config);
}

// This function is for initializing the database pool
pub async fn init_pool() -> Result<PgPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    PgPool::connect(&database_url).await
}
