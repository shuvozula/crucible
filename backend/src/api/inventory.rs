use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/inventory", web::get().to(get_inventory))
        .route("/api/inventory", web::post().to(create_inventory))
        .route("/api/inventory/{id}", web::get().to(get_inventory_by_id))
        .route("/api/inventory/{id}", web::put().to(update_inventory))
        .route("/api/inventory/{id}", web::delete().to(delete_inventory));
}

/// `quantity_allocated` is the slice work orders may promise, so it can never
/// exceed what is on hand. Checked here rather than left to a CHECK constraint:
/// the answer is a readable 422, and the same rule will gate reservations when
/// work orders start writing it.
fn validate_counts(quantity: i32, allocated: i32) -> Result<(), String> {
    if quantity < 0 {
        return Err("quantity cannot be negative".to_string());
    }
    if allocated < 0 {
        return Err("quantity_allocated cannot be negative".to_string());
    }
    if allocated > quantity {
        return Err(format!("cannot allocate {allocated} of {quantity} on hand"));
    }
    Ok(())
}

/// A stock row plus the asset it counts. The list is unreadable as bare
/// `(asset_id, quantity)` pairs, so the asset identity rides along.
async fn get_inventory(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::inventory_service::get_all_inventory(&db).await {
        Ok(rows) => {
            // asset id -> (code, name, procurement). An assets failure degrades to
            // unnamed rows rather than failing the whole list — same shape as the
            // bom_map in api/assets.rs.
            let asset_map: std::collections::HashMap<i32, (String, String, String)> =
                crate::services::assets_service::get_all_assets(&db)
                    .await
                    .map(|assets| {
                        assets
                            .into_iter()
                            .map(|a| {
                                (
                                    a.id,
                                    (
                                        a.asset_code,
                                        a.name,
                                        // Wire spelling the frontend's PROCUREMENT_COLORS keys on.
                                        format!("{:?}", a.procurement_type).to_lowercase(),
                                    ),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            // Asset value (BOM roll-up or purchased unit cost) for the detail
            // view's cost panel; degrades to no cost keys rather than failing the
            // whole list — same shape as the `values` fetch in api/assets.rs.
            let values = crate::services::xboms_service::asset_values(&db).await.unwrap_or_default();

            let data: Vec<serde_json::Value> = rows
                .into_iter()
                .map(|r| {
                    let (asset_code, asset_name, procurement_type) =
                        asset_map.get(&r.asset_id).cloned().unwrap_or_default();
                    let mut row = json!({
                        "id": r.id,
                        "asset_id": r.asset_id,
                        "asset_code": asset_code,
                        "asset_name": asset_name,
                        "procurement_type": procurement_type,
                        "quantity": r.quantity,
                        "quantity_allocated": r.quantity_allocated,
                        // Derived, never stored: what is still free to promise.
                        "quantity_available": r.quantity - r.quantity_allocated,
                        "updated_at": r.updated_at,
                    });
                    // snake_case like the rest of this payload. Omitted when the
                    // asset has no price and no BOM (or the roll-up failed) — the
                    // panel renders "—" rather than a misleading zero.
                    if let Some(v) = values.get(&r.asset_id) {
                        row["rolled_up_cost"] = serde_json::to_value(v.total).unwrap_or_default();
                        row["unpriced_count"] = json!(v.unpriced_count);
                    }
                    row
                })
                .collect();
            Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": data })))
        }
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch inventory: {e}") }))),
    }
}

async fn get_inventory_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::inventory_service::get_inventory_by_id(&db, *path).await {
        Ok(Some(row)) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({ "status": "error", "message": "Inventory row not found" }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch inventory row: {e}") }))),
    }
}

async fn create_inventory(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::inventory::ActiveModel;
    use sea_orm::ActiveValue;

    let data = body.into_inner();
    let Some(asset_id) = data["asset_id"].as_i64() else {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": "asset_id is required" })));
    };

    // One stock row per asset. Without this check uq_inventory_asset_id rejects the
    // insert with a raw `duplicate key value violates unique constraint` in a 500.
    let claimed = crate::services::inventory_service::find_inventory_for_asset(&db, asset_id as i32).await;
    if matches!(claimed, Ok(Some(_))) {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({
            "status": "error",
            "message": "That asset already has an inventory row — edit its count instead."
        })));
    }

    let quantity = data["quantity"].as_i64().unwrap_or(0) as i32;
    let quantity_allocated = data["quantity_allocated"].as_i64().unwrap_or(0) as i32;
    if let Err(msg) = validate_counts(quantity, quantity_allocated) {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": msg })));
    }

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        asset_id: ActiveValue::Set(asset_id as i32),
        quantity: ActiveValue::Set(quantity),
        quantity_allocated: ActiveValue::Set(quantity_allocated),
        updated_at: ActiveValue::Set(Utc::now().naive_utc()),
    };
    match crate::services::inventory_service::create_inventory(&db, &active_model).await {
        Ok(row) => Ok(HttpResponse::Created().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to create inventory row: {e}") }))),
    }
}

/// Counts only. `asset_id` is immutable — see `update_inventory_counts`.
///
/// Both counts are required rather than optional: defaulting a missing
/// `quantity_allocated` to 0 would silently release a reservation the caller
/// never meant to touch.
async fn update_inventory(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    let data = body.into_inner();
    let Some(quantity) = data["quantity"].as_i64() else {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": "quantity is required" })));
    };
    let Some(quantity_allocated) = data["quantity_allocated"].as_i64() else {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": "quantity_allocated is required" })));
    };
    if let Err(msg) = validate_counts(quantity as i32, quantity_allocated as i32) {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({ "status": "error", "message": msg })));
    }
    match crate::services::inventory_service::update_inventory_counts(&db, *path, quantity as i32, quantity_allocated as i32).await {
        Ok(Some(row)) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({ "status": "error", "message": "Inventory row not found" }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to update inventory row: {e}") }))),
    }
}

async fn delete_inventory(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::inventory_service::delete_inventory(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "message": "Inventory row deleted" }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({ "status": "error", "message": "Inventory row not found" }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to delete inventory row: {e}") }))),
    }
}