use actix_web::{web, HttpResponse, Result};
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health_check))
        .route("/production", web::get().to(get_production_data))
        .route("/quality", web::get().to(get_quality_data))
        .route("/maintenance", web::get().to(get_maintenance_data));
}

async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "status": "healthy",
        "service": "crucible-backend"
    })))
}

async fn get_production_data() -> Result<HttpResponse> {
    // Placeholder - would connect to database in a real implementation
    Ok(HttpResponse::Ok().json("Production data endpoint"))
}

async fn get_quality_data() -> Result<HttpResponse> {
    // Placeholder - would connect to database in a real implementation
    Ok(HttpResponse::Ok().json("Quality data endpoint"))
}

async fn get_maintenance_data() -> Result<HttpResponse> {
    // Placeholder - would connect to database in a real implementation
    Ok(HttpResponse::Ok().json("Maintenance data endpoint"))
}