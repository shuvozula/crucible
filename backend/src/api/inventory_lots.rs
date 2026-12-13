use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use sea_orm::DatabaseConnection;
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::models::inventory_lots::Model as InventoryLotModel;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/inventory-lots", web::get().to(get_inventory_lots))
        .route("/api/inventory-lots", web::post().to(create_inventory_lot))
        .route("/api/inventory-lots/{id}", web::get().to(get_inventory_lot_by_id))
        .route("/api/inventory-lots/{id}", web::put().to(update_inventory_lot))
        .route("/api/inventory-lots/{id}", web::delete().to(delete_inventory_lot));
}

// ── Response helpers ────────────────────────────────────────────────────────
// Every handler returns `Ok(HttpResponse)`, never `Err`, so the
// `{status, message}` envelope survives — an actix `Err` becomes a bare 500
// with no message for the UI to show. Same helpers as `api/inventory_items.rs`.

fn unprocessable(message: &str) -> HttpResponse {
    HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": message }))
}

fn not_found(message: &str) -> HttpResponse {
    HttpResponse::NotFound().json(json!({ "status": "error", "message": message }))
}

fn server_error(message: &str) -> HttpResponse {
    HttpResponse::InternalServerError().json(json!({ "status": "error", "message": message }))
}

/// A present-but-empty string is absent: the UI's form sends `""` for a field
/// the user cleared. Same rule as `opt_str` in `api/inventory_items.rs`.
fn opt_str(data: &serde_json::Value, field: &str) -> Option<String> {
    data.get(field)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// cage id -> (code, name). A cages failure degrades to unnamed rows rather
/// than failing the whole list — the same shape as `asset_map` in
/// `api/inventory_items.rs`.
async fn cage_map(db: &DatabaseConnection) -> HashMap<i32, (String, String)> {
    crate::services::cage_service::get_all_cages(db)
        .await
        .map(|cages| cages.into_iter().map(|c| (c.id, (c.code, c.name))).collect())
        .unwrap_or_default()
}

/// One cage lot on the wire, enriched with the cage it lives in — a bare
/// `cage_id` is unreadable in the catalog table.
fn to_json(r: &InventoryLotModel, cage_map: &HashMap<i32, (String, String)>) -> Value {
    let (cage_code, cage_name) = cage_map.get(&r.cage_id).cloned().unwrap_or_default();
    json!({
        "id": r.id,
        "cage_id": r.cage_id,
        "cage_code": cage_code,
        "cage_name": cage_name,
        "lot_number": r.lot_number,
        "created_at": r.created_at,
        "updated_at": r.updated_at,
    })
}

async fn get_inventory_lots(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::inventory_lot_service::get_all_inventory_lots(&db).await {
        Ok(rows) => {
            let map = cage_map(&db).await;
            let data: Vec<Value> = rows.iter().map(|r| to_json(r, &map)).collect();
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": data })))
        }
        Err(e) => Ok(server_error(&format!("Failed to fetch cage lots: {e}"))),
    }
}

async fn get_inventory_lot_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::inventory_lot_service::get_inventory_lot_by_id(&db, *path).await {
        Ok(Some(row)) => {
            let map = cage_map(&db).await;
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": to_json(&row, &map) })))
        }
        Ok(None) => Ok(not_found("Cage lot not found")),
        Err(e) => Ok(server_error(&format!("Failed to fetch cage lot: {e}"))),
    }
}

async fn create_inventory_lot(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::inventory_lots::ActiveModel;
    use sea_orm::ActiveValue;

    let data = body.into_inner();
    let Some(cage_id) = data["cage_id"].as_i64().map(|v| v as i32) else {
        return Ok(unprocessable("cage_id is required"));
    };
    let Some(lot_number) = opt_str(&data, "lot_number") else {
        return Ok(unprocessable("lot_number is required"));
    };
    if let Err(msg) = validate_lot_place(&db, cage_id, &lot_number, i32::MIN).await {
        return Ok(unprocessable(&msg));
    }

    let now = Utc::now().naive_utc();
    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        cage_id: ActiveValue::Set(cage_id),
        lot_number: ActiveValue::Set(lot_number),
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };
    match crate::services::inventory_lot_service::create_inventory_lot(&db, &active_model).await {
        Ok(row) => Ok(HttpResponse::Created().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(server_error(&format!("Failed to create cage lot: {e}"))),
    }
}

/// Merge semantics: an absent field keeps its stored value, so a PUT may
/// rename a lot or move it between cages without resending both. The effective
/// (cage, number) pair is re-validated for uniqueness against every *other*
/// catalog entry — that is the "move" case the spec calls out.
async fn update_inventory_lot(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use sea_orm::ActiveValue;

    let data = body.into_inner();
    let existing = match crate::services::inventory_lot_service::get_inventory_lot_by_id(&db, *path).await {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(not_found("Cage lot not found")),
        Err(e) => return Ok(server_error(&format!("Failed to fetch cage lot: {e}"))),
    };

    let supplied_cage = data["cage_id"].as_i64().map(|v| v as i32);
    let supplied_number = opt_str(&data, "lot_number");
    if supplied_cage.is_none() && supplied_number.is_none() {
        return Ok(unprocessable("nothing to update: send cage_id and/or lot_number"));
    }
    let cage_id = supplied_cage.unwrap_or(existing.cage_id);
    let lot_number = supplied_number.unwrap_or_else(|| existing.lot_number.clone());

    if let Err(msg) = validate_lot_place(&db, cage_id, &lot_number, *path).await {
        return Ok(unprocessable(&msg));
    }

    let mut active: crate::models::inventory_lots::ActiveModel = existing.into();
    active.cage_id = ActiveValue::Set(cage_id);
    active.lot_number = ActiveValue::Set(lot_number);
    active.updated_at = ActiveValue::Set(Utc::now().naive_utc());

    // Existence was settled above; SeaORM's `update` answers Ok regardless.
    match crate::services::inventory_lot_service::update_inventory_lot(&db, &active).await {
        Ok(row) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(server_error(&format!("Failed to update cage lot: {e}"))),
    }
}

async fn delete_inventory_lot(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    // An assigned lot record keeps its stock; the FK nulls the assignment.
    match crate::services::inventory_lot_service::delete_inventory_lot(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "message": "Cage lot deleted" }))),
        Ok(false) => Ok(not_found("Cage lot not found")),
        Err(e) => Ok(server_error(&format!("Failed to delete cage lot: {e}"))),
    }
}

/// The lot must live in a cage the database knows, and no *other* catalog
/// entry may already claim the (cage, number) pair. `self_id` lets a PUT keep
/// its own pair without tripping the uniqueness check — the same shape as
/// `check_serial_free` in `api/inventory_items.rs`. Both answers are readable
/// 422s; `uq_inventory_lots_cage_lot` is the race-proof backstop.
async fn validate_lot_place(db: &DatabaseConnection, cage_id: i32, lot_number: &str, self_id: i32) -> std::result::Result<(), String> {
    match crate::services::cage_service::get_cage_by_id(db, cage_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return Err(format!("Cage {cage_id} does not exist")),
        Err(e) => return Err(format!("Failed to check cage {cage_id}: {e}")),
    }
    match crate::services::inventory_lot_service::find_inventory_lot_by_cage(db, cage_id, lot_number).await {
        Ok(Some(existing)) if existing.id != self_id => {
            Err(format!("Lot {lot_number} already exists in that cage"))
        }
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to check lot {lot_number}: {e}")),
    }
}
