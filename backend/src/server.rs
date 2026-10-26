use actix_web::{web, App, HttpResponse, Result, HttpServer, middleware::Logger};
use serde::Serialize;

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
       .route("/", web::get().to(index));
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    HttpServer::new(|| {
        App::new()
            .wrap(Logger::default())
            .configure(config)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}