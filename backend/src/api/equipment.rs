use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use sea_orm::{ActiveValue, DatabaseConnection, IntoActiveModel};
use serde_json::{json, Value};

/// Registers the equipment registry routes.
///
/// The collection is reachable under both the bare and `/api` prefixes (house
/// convention, `api/tools.rs`); the id path is ONE `web::resource` under `/api`
/// only. Registering the same path twice leaves the second set unreachable as a
/// silent 405 — `api/assets.rs` documents the trap and `assets_api_test.rs`
/// proves it, so get/put/delete share one resource here.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/equipment", web::get().to(list_equipment))
        .route("/api/equipment", web::get().to(list_equipment))
        .route("/equipment", web::post().to(create_equipment))
        .route("/api/equipment", web::post().to(create_equipment))
        .service(
            web::resource("/api/equipment/{id}")
                .route(web::get().to(get_equipment))
                .route(web::put().to(update_equipment))
                .route(web::delete().to(delete_equipment)),
        );
}

// ── Response helpers ────────────────────────────────────────────────────────
// Every handler returns `Ok(HttpResponse)`, never `Err`, so the
// `{status, message}` envelope survives. Same helpers as `api/work_stations.rs`.

fn unprocessable(message: &str) -> HttpResponse {
    HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": message }))
}

fn not_found(message: &str) -> HttpResponse {
    HttpResponse::NotFound().json(json!({ "status": "error", "message": message }))
}

fn server_error(message: &str) -> HttpResponse {
    HttpResponse::InternalServerError().json(json!({ "status": "error", "message": message }))
}

fn opt_str(data: &Value, field: &str) -> Option<String> {
    data.get(field)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Reads an optional integer field; `null`/absent → `None`, a JSON number →
/// `Some`. Rejects non-numeric values readably (a 422, not a panic).
fn opt_i32(data: &Value, field: &str) -> Result<Option<i32>, String> {
    match data.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_i64()
            .map(|n| Some(n as i32))
            .ok_or_else(|| format!("{field} must be an integer")),
    }
}

/// Reads an optional float field (`pos_x`/`pos_y`); same rules as `opt_i32`.
fn opt_f64(data: &Value, field: &str) -> Result<Option<f64>, String> {
    match data.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_f64()
            .map(Some)
            .ok_or_else(|| format!("{field} must be a number")),
    }
}

/// An instance that is in no work center *and* binned in no cage lot is a lost
/// item — the registry refuses to create or leave one. `located` counts the
/// station too: the picker always sends the pair, and `WorkCenters.tsx` unassign
/// clears only the station, so a center-less station row still reads as placed.
fn lost_item(work_center_id: Option<i32>, work_station_id: Option<i32>, inventory_lot_id: Option<i32>) -> Option<String> {
    if work_center_id.is_none() && work_station_id.is_none() && inventory_lot_id.is_none() {
        return Some(
            "Unplaced equipment must be binned in an Inventory cage lot — give it a work center or a cage lot".to_string(),
        );
    }
    None
}

/// Lists every equipment instance with its machine-type asset joined in.
async fn list_equipment(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    let db = db.into_inner();
    match crate::services::equipment_service::get_all_equipment(&db).await {
        Ok(rows) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": rows }))),
        Err(e) => Ok(server_error(&format!("Failed to load equipment: {e}"))),
    }
}

/// Fetches one instance. 404 when no row carries the id.
async fn get_equipment(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    let db = db.into_inner();
    match crate::services::equipment_service::get_equipment_by_id(&db, *path).await {
        Ok(Some(row)) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row }))),
        Ok(None) => Ok(not_found("Equipment not found")),
        Err(e) => Ok(server_error(&format!("Failed to fetch equipment: {e}"))),
    }
}

/// Creates an instance of an existing machine-type asset. Body:
/// `{asset_id (required), description?, work_center_id?, work_station_id?,
/// pos_x?, pos_y?, inventory_lot_id?}` — the serial number is generated
/// server-side and never accepted from the client. Placement never touches
/// inventory: the registry records what the shop owns and where it stands, not
/// what is on the shelf. An instance in no work center must name a cage lot,
/// or it is a lost item and the request 422s.
async fn create_equipment(db: web::Data<DatabaseConnection>, body: web::Json<Value>) -> Result<HttpResponse> {
    let db = db.into_inner();
    let data = body.into_inner();
    let asset_id = match data.get("asset_id").and_then(|v| v.as_i64()) {
        Some(id) => id as i32,
        None => return Ok(unprocessable("asset_id is required")),
    };
    // The type must already exist: find-or-create by name would mint an asset the
    // Assets board cannot flag `is_equipment`, so it would never read as equipment.
    match crate::services::assets_service::get_asset_by_id(&db, asset_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return Ok(unprocessable(&format!("Asset {asset_id} does not exist"))),
        Err(e) => return Ok(server_error(&format!("Failed to fetch asset: {e}"))),
    };

    let (work_center_id, work_station_id) = match (opt_i32(&data, "work_center_id"), opt_i32(&data, "work_station_id")) {
        (Ok(c), Ok(s)) => (c, s),
        (Err(e), _) | (_, Err(e)) => return Ok(unprocessable(&e)),
    };
    // A station id that names no row would otherwise surface as a raw Postgres
    // foreign-key violation behind a 500.
    if let Some(id) = work_station_id {
        match crate::services::work_stations_service::get_work_station_by_id(&db, id).await {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(unprocessable(&format!("Work station {id} does not exist"))),
            Err(e) => return Ok(server_error(&format!("Failed to fetch work station: {e}"))),
        }
    }
    let (pos_x, pos_y) = match (opt_f64(&data, "pos_x"), opt_f64(&data, "pos_y")) {
        (Ok(x), Ok(y)) => (x, y),
        (Err(e), _) | (_, Err(e)) => return Ok(unprocessable(&e)),
    };
    let inventory_lot_id = match opt_i32(&data, "inventory_lot_id") {
        Ok(v) => v,
        Err(e) => return Ok(unprocessable(&e)),
    };
    if let Some(id) = inventory_lot_id {
        match crate::services::inventory_lot_service::get_inventory_lot_by_id(&db, id).await {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(unprocessable(&format!("Cage lot {id} does not exist"))),
            Err(e) => return Ok(server_error(&format!("Failed to fetch cage lot: {e}"))),
        }
    }
    if let Some(e) = lost_item(work_center_id, work_station_id, inventory_lot_id) {
        return Ok(unprocessable(&e));
    }

    match crate::services::equipment_service::create_equipment(
        &db,
        asset_id,
        opt_str(&data, "description"),
        work_center_id,
        work_station_id,
        pos_x,
        pos_y,
        inventory_lot_id,
    )
    .await
    {
        Ok(row) => Ok(HttpResponse::Created().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(server_error(&format!("Failed to create equipment: {e}"))),
    }
}

/// Merge semantics: an absent field keeps its stored value, and an explicit
/// `null` on a placement column clears it (same rule `api/work_stations.rs` uses
/// for `description`). Moving or clearing a placement never touches inventory.
async fn update_equipment(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<Value>) -> Result<HttpResponse> {
    let db = db.into_inner();
    let data = body.into_inner();
    let existing = match crate::services::equipment_service::get_equipment_by_id(&db, *path).await {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(not_found("Equipment not found")),
        Err(e) => return Ok(server_error(&format!("Failed to fetch equipment: {e}"))),
    };

    let (work_center_id, work_station_id) = match (opt_i32(&data, "work_center_id"), opt_i32(&data, "work_station_id")) {
        (Ok(c), Ok(s)) => (c, s),
        (Err(e), _) | (_, Err(e)) => return Ok(unprocessable(&e)),
    };
    if let Some(id) = work_station_id {
        match crate::services::work_stations_service::get_work_station_by_id(&db, id).await {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(unprocessable(&format!("Work station {id} does not exist"))),
            Err(e) => return Ok(server_error(&format!("Failed to fetch work station: {e}"))),
        }
    }
    let (pos_x, pos_y) = match (opt_f64(&data, "pos_x"), opt_f64(&data, "pos_y")) {
        (Ok(x), Ok(y)) => (x, y),
        (Err(e), _) | (_, Err(e)) => return Ok(unprocessable(&e)),
    };
    let inventory_lot_id = match opt_i32(&data, "inventory_lot_id") {
        Ok(v) => v,
        Err(e) => return Ok(unprocessable(&e)),
    };
    if let Some(id) = inventory_lot_id {
        match crate::services::inventory_lot_service::get_inventory_lot_by_id(&db, id).await {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(unprocessable(&format!("Cage lot {id} does not exist"))),
            Err(e) => return Ok(server_error(&format!("Failed to fetch cage lot: {e}"))),
        }
    }
    // The invariant holds on the *merged* row, not on the fields the request
    // happened to name — `{"work_center_id": null}` alone 422s unless the same
    // body bins the machine.
    let eff_center = if data.get("work_center_id").is_some() { work_center_id } else { existing.equipment.work_center_id };
    let eff_station = if data.get("work_station_id").is_some() { work_station_id } else { existing.equipment.work_station_id };
    let eff_lot = if data.get("inventory_lot_id").is_some() { inventory_lot_id } else { existing.equipment.inventory_lot_id };
    if let Some(e) = lost_item(eff_center, eff_station, eff_lot) {
        return Ok(unprocessable(&e));
    }

    let mut active = existing.equipment.clone().into_active_model();
    if let Some(desc) = data.get("description") {
        active.description = ActiveValue::Set(desc.as_str().map(str::to_string));
    }
    // The nullable columns test *presence*, not value, so `{"work_station_id":
    // null}` clears while an omitted key keeps the stored placement.
    if data.get("work_center_id").is_some() {
        active.work_center_id = ActiveValue::Set(work_center_id);
    }
    if data.get("work_station_id").is_some() {
        active.work_station_id = ActiveValue::Set(work_station_id);
    }
    if data.get("pos_x").is_some() {
        active.pos_x = ActiveValue::Set(pos_x);
    }
    if data.get("pos_y").is_some() {
        active.pos_y = ActiveValue::Set(pos_y);
    }
    if data.get("inventory_lot_id").is_some() {
        active.inventory_lot_id = ActiveValue::Set(inventory_lot_id);
    }
    active.updated_at = ActiveValue::Set(Utc::now().naive_utc());

    match crate::services::equipment_service::update_equipment(&db, &active).await {
        Ok(row) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(server_error(&format!("Failed to update equipment: {e}"))),
    }
}

/// Deletes one instance. Nothing is returned to stock — placing never consumed it.
async fn delete_equipment(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    let db = db.into_inner();
    match crate::services::equipment_service::delete_equipment(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "message": "Equipment deleted" }))),
        Ok(false) => Ok(not_found("Equipment not found")),
        Err(e) => Ok(server_error(&format!("Failed to delete equipment: {e}"))),
    }
}
