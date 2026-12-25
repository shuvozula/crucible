use actix_web::{web, HttpResponse, Result};
use chrono::{NaiveDate, NaiveDateTime, Utc};
use sea_orm::{ColumnTrait, EntityTrait, Order, QueryFilter, QueryOrder, DatabaseConnection};
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::models::inventory_items::Model as InventoryItemModel;
use crate::models::assets::Model as AssetModel;
use crate::models::equipment::{Column as EquipmentColumn, Entity as Equipment};
use crate::models::tools::{Column as ToolColumn, Entity as Tool};
use crate::models::work_centers::{Entity as WorkCenter, Model as WorkCenterModel};
use crate::models::work_stations::{Entity as WorkStation, Model as WorkStationModel};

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

/// asset id -> where the lot's committed unit physically stands, resolved by the
/// database out of the `equipment` and `tools` registries that own placement.
/// Derived on every read: a stored copy would drift the moment an instance is
/// placed or moved. Only an instance with a work center counts — one shelved in
/// a cage bin is stored, not allocated. A failed fetch degrades to no allocation
/// rather than failing the list, same as `asset_map`.
///
/// `asset_ids` is exactly the set the caller is about to serve and goes into both
/// registries as an `IN`, so the scan tracks the page instead of the shop floor.
/// `pub(crate)`: `api/inventory_lots.rs` reuses it for the items-by-lot route.
pub(crate) async fn allocation_map(
    db: &DatabaseConnection,
    asset_ids: &[i32],
) -> HashMap<i32, Value> {
    let mut out: HashMap<i32, Value> = HashMap::new();
    if asset_ids.is_empty() {
        return out;
    }

    // Equipment first, each query ordered by id, so first-seen also means the
    // lowest instance id: one lot record is one unit, and it names one home.
    for (row, center, station) in placed_equipment(db, asset_ids).await {
        if let Some(center) = center {
            out.entry(row.asset_id)
                .or_insert_with(|| placement("equipment", row.id, &center, station.as_ref()));
        }
    }

    for (row, center, station) in placed_tools(db, asset_ids).await {
        if let Some(center) = center {
            out.entry(row.asset_id)
                .or_insert_with(|| placement("tool", row.id, &center, station.as_ref()));
        }
    }

    out
}

/// Instances of the given assets that stand at a work center, with the center
/// and station joined in — one round trip per registry, `IN`-bounded to the
/// assets being served, and `is_not_null` keeps the join free of NULL centers.
async fn placed_equipment(
    db: &DatabaseConnection,
    asset_ids: &[i32],
) -> Vec<(
    crate::models::equipment::Model,
    Option<WorkCenterModel>,
    Option<WorkStationModel>,
)> {
    Equipment::find()
        .find_also_related(WorkCenter)
        .find_also_related(WorkStation)
        .filter(EquipmentColumn::AssetId.is_in(asset_ids.to_vec()))
        .filter(EquipmentColumn::WorkCenterId.is_not_null())
        .order_by(EquipmentColumn::Id, Order::Asc)
        .all(db)
        .await
        .unwrap_or_default()
}

/// The tools twin of [`placed_equipment`].
async fn placed_tools(
    db: &DatabaseConnection,
    asset_ids: &[i32],
) -> Vec<(
    crate::models::tools::Model,
    Option<WorkCenterModel>,
    Option<WorkStationModel>,
)> {
    Tool::find()
        .find_also_related(WorkCenter)
        .find_also_related(WorkStation)
        .filter(ToolColumn::AssetId.is_in(asset_ids.to_vec()))
        .filter(ToolColumn::WorkCenterId.is_not_null())
        .order_by(ToolColumn::Id, Order::Asc)
        .all(db)
        .await
        .unwrap_or_default()
}

/// The `allocated_to` payload: what holds the unit, and the `CENTER · STATION`
/// label the UI links to. A station's code is preferred over its name when both
/// are set, matching how the floor map labels a bay. `work_station_id` rides
/// along so the link can open that station's drawer, not just the center.
fn placement(
    kind: &'static str,
    instance_id: i32,
    center: &WorkCenterModel,
    station: Option<&WorkStationModel>,
) -> Value {
    let bay = station.map(|s| if s.code.is_empty() { s.name.as_str() } else { s.code.as_str() });
    json!({
        "kind": kind,
        "instance_id": instance_id,
        "work_center_id": center.id,
        "work_station_id": station.map(|s| s.id),
        "location": format!(
            "{}{}",
            center.code,
            bay.map(|b| format!(" · {b}")).unwrap_or_default(),
        ),
    })
}

/// One lot record on the wire. `quantity_available` is derived, never stored —
/// it is the figure a Work Order will check before promising stock. `asset` is
/// the row the service joined in; null renders the record unnamed rather than
/// failing the list.
/// `pub(crate)`: `api/inventory_lots.rs` reuses it so the items-by-lot rows are
/// identical in shape to this list.
pub(crate) fn to_json(
    r: &InventoryItemModel,
    asset: Option<&AssetModel>,
    allocation_map: &HashMap<i32, Value>,
) -> Value {
    let (asset_code, asset_name) = asset
        .map(|a| (a.asset_code.clone(), a.name.clone()))
        .unwrap_or_default();
    json!({
        "id": r.id,
        "asset_id": r.asset_id,
        "asset_code": asset_code,
        "asset_name": asset_name,
        "quantity": r.quantity,
        "quantity_allocated": r.quantity_allocated,
        "quantity_available": r.quantity - r.quantity_allocated,
        "license_plate_number": r.license_plate_number,
        "serial_number": r.serial_number,
        "supplier_lot_number": r.supplier_lot_number,
        "manufacture_date": r.manufacture_date,
        "expiration_date": r.expiration_date,
        "parent_work_order_id": r.parent_work_order_id,
        "inventory_lot_id": r.inventory_lot_id,
        // Null when nothing holds this unit — unbinned, or binned in a cage.
        "allocated_to": allocation_map.get(&r.asset_id).cloned().unwrap_or(Value::Null),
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

/// An assignment must point at a cage lot the database knows. Many lot
/// records may share one cage lot (`m20261214_024` dropped the unique index),
/// so existence is the whole check — a bad id would otherwise surface as a
/// raw FK-violation 500 instead of a readable 422.
async fn validate_lot_assignment(db: &DatabaseConnection, lot_id: Option<i32>) -> std::result::Result<(), String> {
    let Some(lot_id) = lot_id else { return Ok(()); };
    match crate::services::inventory_lot_service::get_inventory_lot_by_id(db, lot_id).await {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(format!("Cage lot {lot_id} does not exist")),
        Err(e) => Err(format!("Failed to check cage lot {lot_id}: {e}")),
    }
}

// ── Handlers ────────────────────────────────────────────────────────────────

/// Every lot record, enriched with the asset it belongs to.
async fn get_inventory_items(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::inventory_items_service::get_all_inventory_items(&db).await {
        Ok(rows) => {
            let asset_ids: Vec<i32> = rows.iter().map(|(r, _)| r.asset_id).collect();
            let alloc = allocation_map(&db, &asset_ids).await;
            let data: Vec<Value> = rows.iter().map(|(r, a)| to_json(r, a.as_ref(), &alloc)).collect();
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": data })))
        }
        Err(e) => Ok(server_error(&format!("Failed to fetch lot records: {e}"))),
    }
}

async fn get_inventory_item_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::inventory_items_service::get_inventory_item_by_id(&db, *path).await {
        Ok(Some((row, asset))) => {
            let ids = [row.asset_id];
            let alloc = allocation_map(&db, &ids).await;
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": to_json(&row, asset.as_ref(), &alloc) })))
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
    if let Err(msg) = validate_lot_assignment(&db, input.inventory_lot_id).await {
        return Ok(unprocessable(&msg));
    }

    let now = Utc::now().naive_utc();
    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        asset_id: ActiveValue::Set(asset_id),
        quantity: ActiveValue::Set(input.quantity),
        quantity_allocated: ActiveValue::Set(input.quantity_allocated),
        license_plate_number: ActiveValue::Set(input.license_plate_number),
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
    if let Err(msg) = validate_lot_assignment(&db, input.inventory_lot_id).await {
        return Ok(unprocessable(&msg));
    }

    let existing = match crate::services::inventory_items_service::get_inventory_item_by_id(&db, *path).await {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(not_found("Lot record not found")),
        Err(e) => return Ok(server_error(&format!("Failed to fetch lot record: {e}"))),
    };

    // Converted from the stored row, so `id` and `asset_id` arrive already set
    // and every column not named below keeps its value.
    // A PUT writes this row's own columns; the asset the service joined in is
    // read-only context, so it is dropped here rather than threaded through.
    let (existing, _asset) = existing;
    let mut active: crate::models::inventory_items::ActiveModel = existing.into();
    active.quantity = ActiveValue::Set(input.quantity);
    active.quantity_allocated = ActiveValue::Set(input.quantity_allocated);
    active.license_plate_number = ActiveValue::Set(input.license_plate_number);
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