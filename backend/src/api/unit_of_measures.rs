use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

/**
Configures the unit of measure API routes.

# Args
* `cfg` - A mutable reference to the ServiceConfig to register routes

# Returns
* `()` - Void return type, modifies cfg in place
*/
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/unit-of-measures", web::get().to(get_uoms))
        .route("/api/unit-of-measures/{id}", web::get().to(get_uom_by_id));
}

/**
Retrieves all units of measure from the database.

# Args
* `pool` - Database connection pool

# Returns
* `Result<HttpResponse>` - HTTP response with list of UOMs or error

# Errors
* Returns 500 Internal Server Error if database query fails
*/
async fn get_uoms(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::unit_of_measures_service::get_all_uoms(&db).await {
        Ok(uoms) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": uoms
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch units of measure: {}", e)
        }))),
    }
}

/**
Retrieves a unit of measure by ID from the database.

# Args
* `pool` - Database connection pool
* `id` - Path parameter containing the UOM ID

# Returns
* `Result<HttpResponse>` - HTTP response with UOM data or error

# Errors
* Returns 404 Not Found if UOM doesn't exist
* Returns 500 Internal Server Error if database query fails
*/
async fn get_uom_by_id(
    db: web::Data<DatabaseConnection>,
    id: web::Path<i32>,
) -> Result<HttpResponse> {
    match crate::services::unit_of_measures_service::get_uom_by_id(&db, *id).await {
        Ok(Some(uom)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": uom
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Unit of measure not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch unit of measure: {}", e)
        }))),
    }
}
