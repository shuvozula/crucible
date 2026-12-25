use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/work-stations", web::get().to(get_work_stations))
        .route("/api/work-stations", web::post().to(create_work_station))
        .route("/api/work-stations/{id}", web::get().to(get_work_station_by_id))
        .route("/api/work-stations/{id}", web::put().to(update_work_station))
        .route("/api/work-stations/{id}", web::delete().to(delete_work_station));
}

// ── Response helpers ────────────────────────────────────────────────────────
// Every handler returns `Ok(HttpResponse)`, never `Err`, so the
// `{status, message}` envelope survives. Same helpers as `api/cages.rs`.

fn unprocessable(message: &str) -> HttpResponse {
    HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": message }))
}

fn not_found(message: &str) -> HttpResponse {
    HttpResponse::NotFound().json(json!({ "status": "error", "message": message }))
}

fn server_error(message: &str) -> HttpResponse {
    HttpResponse::InternalServerError().json(json!({ "status": "error", "message": message }))
}

fn opt_str(data: &serde_json::Value, field: &str) -> Option<String> {
    data.get(field)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Reads an optional boolean field (`isActive` on the wire).
fn opt_bool(data: &serde_json::Value, field: &str) -> Option<bool> {
    data.get(field).and_then(|v| v.as_bool())
}

/// Builds one station's JSON payload, nesting the equipment installed at it.
/// Equipment is a registry row now (spec 2026-12-24), so the payload is the
/// joined `EquipmentRow` and speaks snake_case like the rest of its lineage.
fn station_json(
    station: &crate::models::work_stations::Model,
    all_equipment: &[crate::services::equipment_service::EquipmentRow],
) -> serde_json::Value {
    let equipment: Vec<serde_json::Value> = all_equipment
        .iter()
        .filter(|e| e.equipment.work_station_id == Some(station.id))
        .map(|e| {
            json!({
                "id": e.equipment.id,
                "asset_id": e.equipment.asset_id,
                "asset_code": e.asset_code,
                "asset_name": e.asset_name,
                "serial_number": e.equipment.serial_number,
                "pos_x": e.equipment.pos_x,
                "pos_y": e.equipment.pos_y,
            })
        })
        .collect();
    json!({
        "id": station.id,
        "workCenterId": station.work_center_id,
        "code": station.code,
        "name": station.name,
        "description": station.description,
        "kind": station.kind,
        "shape": station.shape,
        "isActive": station.is_active,
        "isCabinet": station.is_cabinet,
        "equipment": equipment,
    })
}

async fn get_work_stations(
    db: web::Data<DatabaseConnection>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let db = db.into_inner();
    // Optional `?work_center_id={id}` filter.
    let stations = match query.get("work_center_id") {
        Some(id_str) => match id_str.parse::<i32>() {
            Ok(id) => crate::services::work_stations_service::get_work_stations_by_center(&db, id).await,
            Err(_) => return Ok(unprocessable("work_center_id must be an integer")),
        },
        None => crate::services::work_stations_service::get_all_work_stations(&db).await,
    };
    let stations = match stations {
        Ok(s) => s,
        Err(e) => return Ok(server_error(&format!("Failed to fetch work stations: {e}"))),
    };
    let equipment = match crate::services::equipment_service::get_all_equipment(&db).await {
        Ok(e) => e,
        Err(e) => return Ok(server_error(&format!("Failed to fetch equipment: {e}"))),
    };
    let data: Vec<serde_json::Value> = stations
        .iter()
        .map(|s| station_json(s, &equipment))
        .collect();
    Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": data })))
}

async fn get_work_station_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    let db = db.into_inner();
    match crate::services::work_stations_service::get_work_station_by_id(&db, *path).await {
        Ok(Some(station)) => {
            let equipment = match crate::services::equipment_service::get_all_equipment(&db).await {
                Ok(e) => e,
                Err(e) => return Ok(server_error(&format!("Failed to fetch equipment: {e}"))),
            };
            Ok(HttpResponse::Ok().json(json!({
                "status": "success",
                "data": station_json(&station, &equipment),
            })))
        }
        Ok(None) => Ok(not_found("Work station not found")),
        Err(e) => Ok(server_error(&format!("Failed to fetch work station: {e}"))),
    }
}

async fn create_work_station(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::work_stations::ActiveModel;
    use sea_orm::ActiveValue;

    let db = db.into_inner();
    let data = body.into_inner();
    let (Some(code), Some(name)) = (opt_str(&data, "code"), opt_str(&data, "name")) else {
        return Ok(unprocessable("code and name are required"));
    };
    let work_center_id = match data.get("workCenterId").and_then(|v| v.as_i64()) {
        Some(id) => id as i32,
        None => return Ok(unprocessable("workCenterId is required")),
    };

    match crate::services::work_stations_service::find_work_station_by_code(&db, &code).await {
        Ok(Some(_)) => return Ok(unprocessable(&format!("Work station code {code} already exists"))),
        Ok(None) => {}
        Err(e) => return Ok(server_error(&format!("Failed to check work station code {code}: {e}"))),
    }

    let kind = opt_str(&data, "kind").unwrap_or_else(|| "bench".to_string());
    // Tool cabinets (spec 2026-12-20 round 3c): the discriminator is set at
    // create only — the update handler never flips it.
    let is_cabinet = opt_bool(&data, "isCabinet").unwrap_or(false);
    // Shape (round 4.5): stations are polygons, not rects. An explicit `shape`
    // ring must fit inside the floor and clear every other station; absent →
    // PostGIS places a default 160×100 rectangle on the first free 40px grid
    // spot (same row-major order the frontend used before placement moved
    // into the database).
    let shape: serde_json::Value = match data.get("shape") {
        None | Some(serde_json::Value::Null) => {
            // Cabinets hang wall-flush as 160×44 closets; stations take the
            // first free 160×100 grid spot.
            let (w, h) = if is_cabinet { (160, 44) } else { (160, 100) };
            let spot = if is_cabinet {
                crate::services::work_stations_service::find_wall_spot(&db, work_center_id, w, h).await
            } else {
                crate::services::work_stations_service::find_free_spot(&db, work_center_id, w, h).await
            };
            let (x, y) = match spot {
                Ok(Some((x, y))) => (x, y),
                Ok(None) => {
                    return Ok(unprocessable(if is_cabinet {
                        "No wall-flush spot fits inside the floor polygon"
                    } else {
                        "No free spot fits inside the floor polygon"
                    }))
                }
                Err(e) => return Ok(server_error(&format!("Failed to find free spot: {e}"))),
            };
            json!([[x, y], [x + w, y], [x + w, y + h], [x, y + h]])
        }
        Some(v) => {
            let ring: Vec<[i32; 2]> = match serde_json::from_value::<Vec<[i32; 2]>>(v.clone()) {
                Ok(r) if r.len() >= 3 => r,
                _ => return Ok(unprocessable("shape must be a JSON array of at least 3 [x, y] points")),
            };
            let shape = serde_json::to_value(&ring).expect("integer pairs always serialize");
            match crate::services::work_stations_service::shape_fits(&db, work_center_id, &shape, None).await {
                Ok(true) => shape,
                Ok(false) => return Ok(unprocessable("Station does not fit inside the work-center polygon.")),
                Err(e) => return Ok(server_error(&format!("Failed to check placement: {e}"))),
            }
        }
    };
    let is_active = opt_bool(&data, "isActive").unwrap_or(true);

    let now = Utc::now().naive_utc();
    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        work_center_id: ActiveValue::Set(work_center_id),
        code: ActiveValue::Set(code),
        name: ActiveValue::Set(name),
        description: ActiveValue::Set(opt_str(&data, "description")),
        kind: ActiveValue::Set(kind),
        is_cabinet: ActiveValue::Set(is_cabinet),
        is_active: ActiveValue::Set(is_active),
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };
    match crate::services::work_stations_service::create_work_station(&db, &active_model).await {
        Ok(mut row) => {
            // The footprint is a geometry column, not an ORM field — store it
            // right after the row (see `set_work_station_shape`).
            if let Err(e) = crate::services::work_stations_service::set_work_station_shape(&db, row.id, &shape).await {
                return Ok(server_error(&format!("Failed to store station shape: {e}")));
            }
            row.shape = shape;
            Ok(HttpResponse::Created().json(json!({ "status": "success", "data": row })))
        }
        Err(e) => Ok(server_error(&format!("Failed to create work station: {e}"))),
    }
}

/// Merge semantics: an absent field keeps its stored value. A supplied code is
/// re-checked for uniqueness against every *other* station.
async fn update_work_station(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    use sea_orm::{ActiveValue, IntoActiveModel};

    let db = db.into_inner();
    let data = body.into_inner();
    let existing = match crate::services::work_stations_service::get_work_station_by_id(&db, *path).await {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(not_found("Work station not found")),
        Err(e) => return Ok(server_error(&format!("Failed to fetch work station: {e}"))),
    };

    let supplied_code = opt_str(&data, "code");
    if let Some(ref code) = supplied_code {
        match crate::services::work_stations_service::find_work_station_by_code(&db, code).await {
            Ok(Some(other)) if other.id != existing.id => {
                return Ok(unprocessable(&format!("Work station code {code} already exists")))
            }
            Ok(_) => {}
            Err(e) => return Ok(server_error(&format!("Failed to check work station code {code}: {e}"))),
        }
    }

    // Shape re-validation (round 4.5): a supplied shape must keep the station
    // inside the floor polygon and clear the other stations — this is what
    // stops a drag through a wall. The station is checked with itself
    // excluded, so re-storing its unchanged shape always passes.
    let new_shape: Option<serde_json::Value> = match data.get("shape") {
        None | Some(serde_json::Value::Null) => None,
        Some(v) => {
            let ring: Vec<[i32; 2]> = match serde_json::from_value::<Vec<[i32; 2]>>(v.clone()) {
                Ok(r) if r.len() >= 3 => r,
                _ => return Ok(unprocessable("shape must be a JSON array of at least 3 [x, y] points")),
            };
            let shape = serde_json::to_value(&ring).expect("integer pairs always serialize");
            match crate::services::work_stations_service::shape_fits(
                &db,
                existing.work_center_id,
                &shape,
                Some(existing.id),
            )
            .await
            {
                Ok(true) => Some(shape),
                Ok(false) => return Ok(unprocessable("Station does not fit inside the work-center polygon.")),
                Err(e) => return Ok(server_error(&format!("Failed to check placement: {e}"))),
            }
        }
    };

    let mut active = existing.clone().into_active_model();
    if let Some(code) = supplied_code {
        active.code = ActiveValue::Set(code);
    }
    if let Some(name) = opt_str(&data, "name") {
        active.name = ActiveValue::Set(name);
    }
    // Same handling as `api/work_centers.rs`: present (even null) overwrites, absent keeps.
    if let Some(desc) = data.get("description") {
        active.description = ActiveValue::Set(desc.as_str().map(str::to_string));
    }
    if let Some(kind) = opt_str(&data, "kind") {
        active.kind = ActiveValue::Set(kind);
    }
    if let Some(is_active) = opt_bool(&data, "isActive") {
        active.is_active = ActiveValue::Set(is_active);
    }
    active.updated_at = ActiveValue::Set(Utc::now().naive_utc());

    match crate::services::work_stations_service::update_work_station(&db, &active).await {
        Ok(mut row) => {
            if let Some(shape) = new_shape {
                if let Err(e) = crate::services::work_stations_service::set_work_station_shape(&db, row.id, &shape).await {
                    return Ok(server_error(&format!("Failed to store station shape: {e}")));
                }
                row.shape = shape;
            }
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row })))
        }
        Err(e) => Ok(server_error(&format!("Failed to update work station: {e}"))),
    }
}

async fn delete_work_station(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    let db = db.into_inner();
    match crate::services::work_stations_service::delete_work_station(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "message": "Work station deleted" }))),
        Ok(false) => Ok(not_found("Work station not found")),
        Err(e) => Ok(server_error(&format!("Failed to delete work station: {e}"))),
    }
}

