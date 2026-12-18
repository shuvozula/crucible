use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;
use std::collections::HashMap;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work-centers", web::get().to(get_work_centers))
        .route("/work-centers/{id}", web::get().to(get_work_center_by_id))
        .route("/api/work-centers", web::get().to(get_work_centers))
        .route("/api/work-centers/{id}", web::get().to(get_work_center_by_id))
        .route("/api/work-centers/{id}", web::put().to(update_work_center))
        .route("/api/work-centers/{id}/free-spot", web::get().to(get_free_spot));
}

// ── Response helpers ────────────────────────────────────────────────────────
// Same envelope helpers as `api/cages.rs`: every handler returns
// `Ok(HttpResponse)` so the `{status, message|data}` shape survives.

fn not_found(message: &str) -> HttpResponse {
    HttpResponse::NotFound().json(json!({ "status": "error", "message": message }))
}

fn unprocessable(message: &str) -> HttpResponse {
    HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": message }))
}

fn server_error(message: &str) -> HttpResponse {
    HttpResponse::InternalServerError().json(json!({ "status": "error", "message": message }))
}

/// work_center_id -> station count, fetched once per request (row-enrichment).
async fn station_counts(db: &DatabaseConnection) -> HashMap<i32, i64> {
    let mut counts: HashMap<i32, i64> = HashMap::new();
    if let Ok(stations) = crate::services::work_stations_service::get_all_work_stations(db).await {
        for s in stations {
            *counts.entry(s.work_center_id).or_default() += 1;
        }
    }
    counts
}

/// Serializes the center (shape rides along on the Model) and adds `stationCount`.
fn center_json(
    center: &crate::models::work_centers::Model,
    station_count: i64,
) -> serde_json::Value {
    let mut value = serde_json::to_value(center).unwrap_or_else(|_| json!({}));
    if let Some(obj) = value.as_object_mut() {
        obj.insert("stationCount".to_string(), json!(station_count));
    }
    value
}

async fn get_work_centers(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::work_centers_service::get_all_work_centers(&db).await {
        Ok(items) => {
            let counts = station_counts(&db).await;
            let data: Vec<serde_json::Value> = items
                .iter()
                .map(|c| center_json(c, counts.get(&c.id).copied().unwrap_or(0)))
                .collect();
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": data })))
        }
        Err(e) => Ok(server_error(&format!("Failed to fetch work centers: {e}"))),
    }
}

async fn get_work_center_by_id(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
) -> Result<HttpResponse> {
    match crate::services::work_centers_service::get_work_center_by_id(&db, *path).await {
        Ok(Some(item)) => {
            let counts = station_counts(&db).await;
            Ok(HttpResponse::Ok().json(json!({
                "status": "success",
                "data": center_json(&item, counts.get(&item.id).copied().unwrap_or(0))
            })))
        }
        Ok(None) => Ok(not_found("Work center not found")),
        Err(e) => Ok(server_error(&format!("Failed to fetch work center: {e}"))),
    }
}

/// Light shape validation: when present, must be a JSON array of
/// `[number, number]` pairs. An empty array is allowed (it clears the outline).
fn valid_shape(shape: &serde_json::Value) -> bool {
    shape
        .as_array()
        .map(|pts| {
            pts.iter().all(|p| {
                p.as_array()
                    .map(|a| a.len() == 2 && a[0].as_f64().is_some() && a[1].as_f64().is_some())
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

/// Partial update: an absent field keeps its stored value. `shape` is validated
/// before it reaches the service.
async fn update_work_center(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    use sea_orm::{ActiveValue, IntoActiveModel};

    let db = db.into_inner();
    let data = body.into_inner();

    let existing = match crate::services::work_centers_service::get_work_center_by_id(&db, *path).await {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(not_found("Work center not found")),
        Err(e) => return Ok(server_error(&format!("Failed to fetch work center: {e}"))),
    };

    if let Some(shape) = data.get("shape") {
        if !valid_shape(shape) {
            return Ok(unprocessable("shape must be a JSON array of [number, number] pairs"));
        }
    }

    let mut active = existing.clone().into_active_model();
    if let Some(name) = data.get("name").and_then(|v| v.as_str()) {
        active.name = ActiveValue::Set(name.to_string());
    }
    if let Some(desc) = data.get("description") {
        active.description = ActiveValue::Set(desc.as_str().map(str::to_string));
    }
    if let Some(loc) = data.get("location") {
        active.location = ActiveValue::Set(loc.as_str().map(str::to_string));
    }
    if let Some(cap) = data.get("capacity") {
        active.capacity = ActiveValue::Set(cap.as_i64().map(|v| v as i32));
    }
    if let Some(is_active) = data.get("isActive").and_then(|v| v.as_bool()) {
        active.is_active = ActiveValue::Set(is_active);
    }
    // The shape is a geometry column, not an ActiveModel field — write it
    // first; the service update then merges the stored ring back into the row
    // it returns for the response.
    if let Some(shape) = data.get("shape") {
        if let Err(e) = crate::services::work_centers_service::set_work_center_shape(&db, *path, shape).await {
            return Ok(server_error(&format!("Failed to update shape: {e}")));
        }
    }

    match crate::services::work_centers_service::update_work_center(&db, *path, &active).await {
        Ok(Some(updated)) => {
            let counts = station_counts(&db).await;
            Ok(HttpResponse::Ok().json(json!({
                "status": "success",
                "data": center_json(&updated, counts.get(&updated.id).copied().unwrap_or(0))
            })))
        }
        Ok(None) => Ok(not_found("Work center not found")),
        Err(e) => Ok(server_error(&format!("Failed to update work center: {e}"))),
    }
}

/// GET /api/work-centers/{id}/free-spot?width&height — the first row-major
/// 40px grid spot where a `width`×`height` station fits entirely inside the
/// floor polygon without overlapping existing stations (PostGIS computes it,
/// round 4). 422 when nothing fits — e.g. an unset or tiny floor.
async fn get_free_spot(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let db = db.into_inner();
    let parse_size = |field: &str, default: i32| -> std::result::Result<i32, HttpResponse> {
        match query.get(field) {
            None => Ok(default),
            Some(s) => match s.parse::<i32>() {
                Ok(n) if n > 0 => Ok(n),
                _ => Err(unprocessable(&format!("{field} must be a positive integer"))),
            },
        }
    };
    let (width, height) = match (parse_size("width", 160), parse_size("height", 100)) {
        (Ok(w), Ok(h)) => (w, h),
        (Err(e), _) | (_, Err(e)) => return Ok(e),
    };
    match crate::services::work_stations_service::find_free_spot(&db, *path, width, height).await {
        Ok(Some((x, y))) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": { "x": x, "y": y }
        }))),
        Ok(None) => Ok(unprocessable("No free spot fits inside the floor polygon")),
        Err(e) => Ok(server_error(&format!("Failed to find free spot: {e}"))),
    }
}