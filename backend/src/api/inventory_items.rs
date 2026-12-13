use actix_web::{web, HttpResponse, Result};
use chrono::{NaiveDate, NaiveDateTime, Utc};
use sea_orm::DatabaseConnection;
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::models::inventory_items::Model as InventoryItemModel;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/inventory-items", web::get().to(get_inventory_items))
        .route("/api/inventory-items", web::post().to(create_inventory_item))
        .route("/api/inventory-items/{id}", web::get().to(get_inventory_item_by_id))
        .route("/api/inventory-items/{id}", web::put().to(update_inventory_item))
        .route("/api/inventory-items/{id}", web::delete().to(delete_inventory_item));
}

// ── Response helpers ────────────────────────────────────────────────────────
// Every handler returns `Ok(HttpResponse)`, never `Err`, so the
// `{status, message}` envelope survives — an actix `Err` becomes a bare 500
// with no message for the UI to show.

fn unprocessable(message: &str) -> HttpResponse {
    HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": message }))
}

fn not_found(message: &str) -> HttpResponse {
    HttpResponse::NotFound().json(json!({ "status": "error", "message": message }))
}

fn server_error(message: &str) -> HttpResponse {
    HttpResponse::InternalServerError().json(json!({ "status": "error", "message": message }))
}

/// asset id -> (code, name). An assets failure degrades to unnamed rows rather
/// than failing the whole list — the same shape as `bom_map` in `api/assets.rs`.
async fn asset_map(db: &DatabaseConnection) -> HashMap<i32, (String, String)> {
    crate::services::assets_service::get_all_assets(db)
        .await
        .map(|assets| assets.into_iter().map(|a| (a.id, (a.asset_code, a.name))).collect())
        .unwrap_or_default()
}

/// One lot record on the wire. `quantity_available` is derived, never stored —
/// it is the figure a Work Order will check before promising stock.
fn to_json(r: &InventoryItemModel, asset_map: &HashMap<i32, (String, String)>) -> Value {
    let (asset_code, asset_name) = asset_map.get(&r.asset_id).cloned().unwrap_or_default();
    json!({
        "id": r.id,
        "asset_id": r.asset_id,
        "asset_code": asset_code,
        "asset_name": asset_name,
        "quantity": r.quantity,
        "quantity_allocated": r.quantity_allocated,
        "quantity_available": r.quantity - r.quantity_allocated,
        "license_plate_number": r.license_plate_number,
        "lot_number": r.lot_number,
        "serial_number": r.serial_number,
        "supplier_lot_number": r.supplier_lot_number,
        "manufacture_date": r.manufacture_date,
        "expiration_date": r.expiration_date,
        "parent_work_order_id": r.parent_work_order_id,
        "inventory_lot_id": r.inventory_lot_id,
        "created_at": r.created_at,
        "updated_at": r.updated_at,
    })
}

// ── Body parsing ────────────────────────────────────────────────────────────

/// The parsed lot payload. `asset_id` is optional here because a PUT may not
/// carry it — the stored row's asset is immutable, exactly as `inventory`'s PUT
/// treats `asset_id`.
struct LotInput {
    asset_id: Option<i32>,
    quantity: i32,
    quantity_allocated: i32,
    license_plate_number: Option<String>,
    lot_number: Option<String>,
    serial_number: Option<String>,
    supplier_lot_number: Option<String>,
    manufacture_date: Option<NaiveDateTime>,
    expiration_date: Option<NaiveDateTime>,
    parent_work_order_id: Option<i32>,
    inventory_lot_id: Option<i32>,
}

/// A present-but-empty string is absent: the UI's form sends `""` for a field
/// the user cleared, and `""` is not a lot number.
fn opt_str(data: &serde_json::Value, field: &str) -> Option<String> {
    data.get(field)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// `YYYY-MM-DD` → midnight that day. The column is a TIMESTAMP so the whole
/// inventory feature carries one wire type; a shelf life is a day, not an instant.
fn parse_day(data: &serde_json::Value, field: &str) -> Result<Option<NaiveDateTime>, String> {
    match opt_str(data, field) {
        None => Ok(None),
        Some(s) => NaiveDate::parse_from_str(&s, "%Y-%m-%d")
            .map(|d| Some(d.and_hms_opt(0, 0, 0).expect("00:00:00 is a valid time")))
            .map_err(|_| format!("`{field}` must be formatted YYYY-MM-DD")),
    }
}

/// Pulls a lot payload apart and validates it. `Err` is a user-facing message,
/// answered as 422 — a bad body never reaches the driver to surface as a 500.
fn parse_lot(data: &serde_json::Value) -> Result<LotInput, String> {
    let quantity = data["quantity"].as_i64().unwrap_or(0) as i32;
    let allocated = data["quantity_allocated"].as_i64().unwrap_or(0) as i32;

    if quantity < 0 {
        return Err("quantity cannot be negative".to_string());
    }
    if allocated < 0 {
        return Err("quantity_allocated cannot be negative".to_string());
    }
    // Double-booking is the whole reason `quantity_allocated` exists.
    if allocated > quantity {
        return Err(format!("cannot allocate {allocated} of a lot holding {quantity}"));
    }

    let manufacture_date = parse_day(data, "manufacture_date")?;
    let expiration_date = parse_day(data, "expiration_date")?;
    if let (Some(m), Some(e)) = (manufacture_date, expiration_date) {
        if e < m {
            return Err("expiration_date cannot precede manufacture_date".to_string());
        }
    }

    Ok(LotInput {
        asset_id: data["asset_id"].as_i64().map(|v| v as i32),
        quantity,
        quantity_allocated: allocated,
        license_plate_number: opt_str(data, "license_plate_number"),
        lot_number: opt_str(data, "lot_number"),
        serial_number: opt_str(data, "serial_number"),
        supplier_lot_number: opt_str(data, "supplier_lot_number"),
        manufacture_date,
        expiration_date,
        parent_work_order_id: data["parent_work_order_id"].as_i64().map(|v| v as i32),
        inventory_lot_id: data["inventory_lot_id"].as_i64().map(|v| v as i32),
    })
}

/// A `parent_work_order_id` the database does not know would surface as a 500
/// carrying a raw FK-violation string, so check it and answer 422 instead.
async fn validate_parent_work_order(db: &DatabaseConnection, id: Option<i32>) -> std::result::Result<(), String> {
    let Some(id) = id else { return Ok(()); };
    match crate::services::work_orders_service::get_work_order_by_id(db, id).await {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(format!("Work order {id} does not exist")),
        Err(e) => Err(format!("Failed to check work order {id}: {e}")),
    }
}

/// One serial number belongs to one physical unit. Checked here rather than left
/// to the partial unique index so the answer is a readable 422, not a 500.
/// `self_id` lets a PUT keep its own serial without tripping the check.
async fn check_serial_free(db: &DatabaseConnection, serial: Option<&String>, self_id: i32) -> std::result::Result<(), String> {
    let Some(serial) = serial else { return Ok(()); };
    match crate::services::inventory_items_service::find_inventory_item_by_serial(db, serial).await {
        Ok(Some(existing)) if existing.id != self_id => {
            Err(format!("Serial {serial} is already tracked on lot {}.", existing.id))
        }
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to check serial {serial}: {e}")),
    }
}

/// One cage lot belongs to one lot record — a tray named after two parts is
/// how stock drifts. Checked here rather than left to the partial unique
/// index so the answer is a readable 422, not a 500. `self_id` lets a PUT
/// keep its own assignment without tripping the check.
async fn check_lot_free(db: &DatabaseConnection, lot_id: Option<i32>, self_id: i32) -> std::result::Result<(), String> {
    let Some(lot_id) = lot_id else { return Ok(()); };
    match crate::services::inventory_lot_service::get_inventory_lot_by_id(db, lot_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return Err(format!("Cage lot {lot_id} does not exist")),
        Err(e) => return Err(format!("Failed to check cage lot {lot_id}: {e}")),
    }
    match crate::services::inventory_lot_service::find_inventory_item_by_lot(db, lot_id).await {
        Ok(Some(existing)) if existing.id != self_id => {
            Err(format!("Cage lot {lot_id} is already assigned to lot record {}.", existing.id))
        }
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to check cage lot {lot_id}: {e}")),
    }
}

// ── Handlers ────────────────────────────────────────────────────────────────

/// Every lot record, enriched with the asset it belongs to.
async fn get_inventory_items(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::inventory_items_service::get_all_inventory_items(&db).await {
        Ok(rows) => {
            let map = asset_map(&db).await;
            let data: Vec<Value> = rows.iter().map(|r| to_json(r, &map)).collect();
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": data })))
        }
        Err(e) => Ok(server_error(&format!("Failed to fetch lot records: {e}"))),
    }
}

async fn get_inventory_item_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::inventory_items_service::get_inventory_item_by_id(&db, *path).await {
        Ok(Some(row)) => {
            let map = asset_map(&db).await;
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": to_json(&row, &map) })))
        }
        Ok(None) => Ok(not_found("Lot record not found")),
        Err(e) => Ok(server_error(&format!("Failed to fetch lot record: {e}"))),
    }
}

async fn create_inventory_item(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::inventory_items::ActiveModel;
    use sea_orm::ActiveValue;

    let data = body.into_inner();
    let input = match parse_lot(&data) {
        Ok(v) => v,
        Err(msg) => return Ok(unprocessable(&msg)),
    };
    let Some(asset_id) = input.asset_id else {
        return Ok(unprocessable("asset_id is required"));
    };
    if let Err(msg) = validate_parent_work_order(&db, input.parent_work_order_id).await {
        return Ok(unprocessable(&msg));
    }
    if let Err(msg) = check_serial_free(&db, input.serial_number.as_ref(), i32::MIN).await {
        return Ok(unprocessable(&msg));
    }
    if let Err(msg) = check_lot_free(&db, input.inventory_lot_id, i32::MIN).await {
        return Ok(unprocessable(&msg));
    }

    let now = Utc::now().naive_utc();
    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        asset_id: ActiveValue::Set(asset_id),
        quantity: ActiveValue::Set(input.quantity),
        quantity_allocated: ActiveValue::Set(input.quantity_allocated),
        license_plate_number: ActiveValue::Set(input.license_plate_number),
        lot_number: ActiveValue::Set(input.lot_number),
        serial_number: ActiveValue::Set(input.serial_number),
        supplier_lot_number: ActiveValue::Set(input.supplier_lot_number),
        manufacture_date: ActiveValue::Set(input.manufacture_date),
        expiration_date: ActiveValue::Set(input.expiration_date),
        parent_work_order_id: ActiveValue::Set(input.parent_work_order_id),
        inventory_lot_id: ActiveValue::Set(input.inventory_lot_id),
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::inventory_items_service::create_inventory_item(&db, &active_model).await {
        Ok(row) => Ok(HttpResponse::Created().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(server_error(&format!("Failed to create lot record: {e}"))),
    }
}

/// Quantity and lot attributes only — `asset_id` is immutable, so moving a lot
/// to a different part is delete-and-re-add.
async fn update_inventory_item(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use sea_orm::ActiveValue;

    let data = body.into_inner();
    // Both counts must be present on a PUT. `parse_lot` defaults them to 0 for a
    // create, where nothing is lost — on an update that default would silently
    // release a reservation the caller never mentioned.
    if data.get("quantity").is_none() || data.get("quantity_allocated").is_none() {
        return Ok(unprocessable("quantity and quantity_allocated are both required"));
    }
    let input = match parse_lot(&data) {
        Ok(v) => v,
        Err(msg) => return Ok(unprocessable(&msg)),
    };
    if let Err(msg) = validate_parent_work_order(&db, input.parent_work_order_id).await {
        return Ok(unprocessable(&msg));
    }
    if let Err(msg) = check_serial_free(&db, input.serial_number.as_ref(), *path).await {
        return Ok(unprocessable(&msg));
    }
    if let Err(msg) = check_lot_free(&db, input.inventory_lot_id, *path).await {
        return Ok(unprocessable(&msg));
    }

    let existing = match crate::services::inventory_items_service::get_inventory_item_by_id(&db, *path).await {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(not_found("Lot record not found")),
        Err(e) => return Ok(server_error(&format!("Failed to fetch lot record: {e}"))),
    };

    // Converted from the stored row, so `id` and `asset_id` arrive already set
    // and every column not named below keeps its value.
    let mut active: crate::models::inventory_items::ActiveModel = existing.into();
    active.quantity = ActiveValue::Set(input.quantity);
    active.quantity_allocated = ActiveValue::Set(input.quantity_allocated);
    active.license_plate_number = ActiveValue::Set(input.license_plate_number);
    active.lot_number = ActiveValue::Set(input.lot_number);
    active.serial_number = ActiveValue::Set(input.serial_number);
    active.supplier_lot_number = ActiveValue::Set(input.supplier_lot_number);
    active.manufacture_date = ActiveValue::Set(input.manufacture_date);
    active.expiration_date = ActiveValue::Set(input.expiration_date);
    active.parent_work_order_id = ActiveValue::Set(input.parent_work_order_id);
    active.inventory_lot_id = ActiveValue::Set(input.inventory_lot_id);
    active.updated_at = ActiveValue::Set(Utc::now().naive_utc());

    // Existence was settled above; SeaORM's `update` answers Ok regardless.
    match crate::services::inventory_items_service::update_inventory_item(&db, &active).await {
        Ok(row) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(server_error(&format!("Failed to update lot record: {e}"))),
    }
}

async fn delete_inventory_item(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::inventory_items_service::delete_inventory_item(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "message": "Lot record deleted" }))),
        Ok(false) => Ok(not_found("Lot record not found")),
        Err(e) => Ok(server_error(&format!("Failed to delete lot record: {e}"))),
    }
}