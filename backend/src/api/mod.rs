use actix_web::{web, HttpResponse, Result};
use serde_json::json;

pub mod users;
pub mod assets;
pub mod work_centers;
pub mod work_orders;
pub mod manufacturing_orders;
pub mod purchase_orders;
pub mod purchase_order_items;
pub mod mboms;
pub mod mbom_items;
pub mod work_instructions;
pub mod work_instruction_steps;
pub mod production_runs;
pub mod quality_control_records;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health_check))
        .route("/production", web::get().to(get_production_data))
        .route("/quality", web::get().to(get_quality_data))
        .route("/maintenance", web::get().to(get_maintenance_data))
        .configure(users::config)
        .configure(assets::config)
        .configure(work_centers::config)
        .configure(work_orders::config)
        .configure(manufacturing_orders::config)
        .configure(purchase_orders::config)
        .configure(purchase_order_items::config)
        .configure(mboms::config)
        .configure(mbom_items::config)
        .configure(work_instructions::config)
        .configure(work_instruction_steps::config)
        .configure(production_runs::config)
        .configure(quality_control_records::config);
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
