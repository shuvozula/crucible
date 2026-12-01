use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use sea_orm::{ActiveValue, DbErr, DatabaseConnection};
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
        .route("/api/unit-of-measures", web::post().to(create_uom))
        .route("/api/unit-of-measures/{id}", web::get().to(get_uom_by_id))
        .route("/api/unit-of-measures/{id}", web::delete().to(delete_uom));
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

/**
Creates a new unit of measure in the database.

# Args
* `db` - Database connection pool
* `body` - JSON body containing code, name, and optional description

# Returns
* `Result<HttpResponse>` - HTTP response with created UOM or error

# Errors
* Returns 500 Internal Server Error if database query fails
*/
async fn create_uom(
    db: web::Data<DatabaseConnection>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    let uom_data = body.into_inner();
    let now = Utc::now().naive_utc();

    let code = uom_data["code"].as_str().unwrap_or("").to_string();
    let name = uom_data["name"].as_str().unwrap_or("").to_string();
    let description: ActiveValue<Option<String>> =
        uom_data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string())))
        .unwrap_or(ActiveValue::NotSet);

    let active_model = crate::models::unit_of_measures::ActiveModel {
        id: ActiveValue::NotSet,
        code: ActiveValue::Set(code),
        name: ActiveValue::Set(name),
        description,
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::unit_of_measures_service::create_uom(&db, &active_model).await {
        Ok(uom) => Ok(HttpResponse::Created().json(json!({ "status": "success", "data": uom }))),
        Err(DbErr::RecordNotInserted) => Ok(
            HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": "A unit of measure with this Code and Name combination already exists." }))
        ),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create unit of measure: {}", e)
        }))),
    }
}

/**
Handles DELETE /api/unit-of-measures/{id} — deletes a unit of measure by ID.

# Args
* `db` - Database connection pool
* `id` - URL path parameter containing the UOM ID

# Returns
* `Result<HttpResponse>` - HTTP 200 on success, 404 if not found, 500 on error
*/
async fn delete_uom(
    db: web::Data<DatabaseConnection>,
    id: web::Path<i32>,
) -> Result<HttpResponse> {
    match crate::services::unit_of_measures_service::delete_uom(&db, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "Unit of measure deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Unit of measure not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete unit of measure: {}", e)
        }))),
    }
}
