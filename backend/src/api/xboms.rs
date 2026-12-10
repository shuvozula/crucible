use actix_web::{web, HttpRequest, HttpResponse, Result};
use sea_orm::{ActiveValue, DatabaseConnection, Iterable};
use serde_json::json;
use chrono::Utc;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/xboms", web::get().to(get_xboms))
        // Before /api/xboms/{id}, so the literal path is not swallowed by the i32 param.
        .route("/api/xboms/statuses", web::get().to(list_statuses))
        .route("/api/xboms/{id}", web::get().to(get_xbom_by_id))
        .route("/api/xboms", web::post().to(create_xbom))
        .route("/api/xboms/{id}", web::put().to(update_xbom))
        .route("/api/xboms/{id}", web::delete().to(delete_xbom));
}

/**
GET /api/xboms/statuses -- returns the BOM status enum for the frontend dropdown.
*/
async fn list_statuses() -> HttpResponse {
    use crate::models::xboms::XbomStatus;
    let data: Vec<serde_json::Value> = XbomStatus::iter()
        .map(|s| json!({ "key": s.to_string(), "label": s.label() }))
        .collect();
    HttpResponse::Ok().json(json!({ "status": "success", "data": data }))
}

/**
A BOM belongs to at most one asset (`uq_xboms_asset_id`), so pointing one at
an asset another BOM already owns is a conflict, not a reassignment.
`self_id` exempts the BOM being edited, so re-saving it unchanged passes.
*/
async fn asset_claim_conflict(db: &DatabaseConnection, asset_id: i32, self_id: Option<i32>) -> Option<String> {
    match crate::services::xboms_service::find_xbom_for_asset(db, asset_id).await {
        Ok(Some(owner)) if self_id != Some(owner.id) => Some(
            "That asset already has a BOM — a BOM belongs to at most one asset.".to_string(),
        ),
        _ => None,
    }
}

async fn get_xboms(db: web::Data<DatabaseConnection>, req: HttpRequest) -> Result<HttpResponse> {
    use crate::api::assets::query_param;
    // Substring filter over name, version and description, case-insensitive.
    // shortcut: filters in memory after the fetch — move to ILIKE in SQL when
    // the xboms table outgrows what a single response should carry.
    let q = query_param(&req, "q").map(|s| s.to_lowercase());
    // available=1 narrows to the BOMs no asset has claimed — the pool every
    // "attach a BOM" picker offers. Narrowed in SQL, never in the browser.
    let available_only = query_param(&req, "available").is_some_and(|s| s == "1");
    let fetched = if available_only {
        crate::services::xboms_service::get_available_xboms(&db).await
    } else {
        crate::services::xboms_service::get_all_xboms(&db).await
    };
    match fetched {
        Ok(items) => {
            let items: Vec<_> = items
                .into_iter()
                .filter(|b| match &q {
                    None => true,
                    Some(q) => {
                        b.name.to_lowercase().contains(q)
                            || b.version.to_lowercase().contains(q)
                            || b.description.as_deref().unwrap_or("").to_lowercase().contains(q)
                    }
                })
                .collect();
            // Subject-asset name/code for the list's yellow "A" tooltip. ?available=1
            // returns only unclaimed rows, so skip the lookup there; an assets
            // failure degrades to unnamed rows rather than failing the list.
            let asset_map: std::collections::HashMap<i32, (String, String)> = if available_only {
                std::collections::HashMap::new()
            } else {
                crate::services::assets_service::get_all_assets(&db)
                    .await
                    .map(|assets| assets.into_iter().map(|a| (a.id, (a.asset_code, a.name))).collect())
                    .unwrap_or_default()
            };
            // Line-item count, for the size marker beside each name on the BOM list
            // and in the Edit-Asset picker. Counted for both list shapes. A failure
            // degrades to zeroes rather than failing the list, like the asset lookup.
            let mut item_counts: std::collections::HashMap<i32, usize> = std::collections::HashMap::new();
            for item in crate::services::xbom_items_service::get_all_xbom_items(&db).await.unwrap_or_default() {
                *item_counts.entry(item.xbom_id).or_insert(0) += 1;
            }
            // Rolled-up subtree cost per BOM, for the green dollar marker beside
            // each name. A failure omits the keys (the UI renders "—") rather
            // than failing the list or showing misleading zeroes.
            let costs = crate::services::xboms_service::rolled_up_costs(&db).await.ok();
            let data: Vec<serde_json::Value> = items
                .into_iter()
                .map(|b| {
                    let mut row = serde_json::to_value(&b).unwrap_or_default();
                    if let Some(obj) = row.as_object_mut() {
                        obj.insert("item_count".to_string(), json!(item_counts.get(&b.id).copied().unwrap_or(0)));
                        if let Some(cost) = costs.as_ref().and_then(|c| c.get(&b.id)) {
                            obj.insert("rolled_up_cost".to_string(), serde_json::to_value(cost.total).unwrap_or_default());
                            obj.insert("unpriced_count".to_string(), json!(cost.unpriced_count));
                            obj.insert("direct_cost".to_string(), serde_json::to_value(cost.direct_cost).unwrap_or_default());
                            obj.insert("direct_unpriced".to_string(), json!(cost.direct_unpriced));
                        }
                        if let Some(aid) = b.asset_id {
                            if let Some((code, name)) = asset_map.get(&aid) {
                                obj.insert("asset_code".to_string(), json!(code));
                                obj.insert("asset_name".to_string(), json!(name));
                            }
                        }
                    }
                    row
                })
                .collect();
            Ok(HttpResponse::Ok().json(json!({"status": "success", "data": data})))
        }
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch XBOMs: {}", e)})))
    }
}

async fn get_xbom_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::xboms_service::get_xbom_by_id(&db, *path).await {
        // Deep-link reloads (/boms/{id}) read the cost off this row, so the
        // same two keys are enriched here; a cost failure omits them.
        Ok(Some(item)) => {
            let mut row = serde_json::to_value(&item).unwrap_or_default();
            if let Ok(costs) = crate::services::xboms_service::rolled_up_costs(&db).await {
                if let (Some(obj), Some(cost)) = (row.as_object_mut(), costs.get(&item.id)) {
                    obj.insert("rolled_up_cost".to_string(), serde_json::to_value(cost.total).unwrap_or_default());
                    obj.insert("unpriced_count".to_string(), json!(cost.unpriced_count));
                    obj.insert("direct_cost".to_string(), serde_json::to_value(cost.direct_cost).unwrap_or_default());
                    obj.insert("direct_unpriced".to_string(), json!(cost.direct_unpriced));
                }
            }
            Ok(HttpResponse::Ok().json(json!({"status": "success", "data": row})))
        }
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch XBOM: {}", e)})))
    }
}

async fn create_xbom(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::xboms::{ActiveModel, XbomStatus};
    use std::str::FromStr;
    let now = Utc::now().naive_utc();
    let data = body.into_inner();

    let target_asset = data.get("asset_id").and_then(|v| v.as_i64()).map(|v| v as i32);
    let asset_id: ActiveValue<Option<i32>> = target_asset.map(|v| ActiveValue::Set(Some(v))).unwrap_or(ActiveValue::NotSet);
    // uq_xboms_asset_id would reject a second claim; answer 422 so the caller
    // gets a reason rather than a database error surfacing as a 500.
    if let Some(n) = target_asset {
        if let Some(msg) = asset_claim_conflict(&db, n, None).await {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({"status": "error", "message": msg})));
        }
    }
    let product_id: ActiveValue<Option<i32>> = data.get("product_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let version: ActiveValue<String> = data.get("version").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<XbomStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| XbomStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::Set(XbomStatus::Draft));
    // `xboms.name` is NOT NULL, so a missing or blank name is a client error
    // rather than a database failure surfacing as a 500.
    let name: ActiveValue<String> = match data.get("name").and_then(|v| v.as_str()).map(str::trim) {
        Some(s) if !s.is_empty() => ActiveValue::Set(s.to_string()),
        _ => return Ok(HttpResponse::UnprocessableEntity().json(json!({"status": "error", "message": "XBOM name is required"}))),
    };

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        asset_id,
        product_id,
        version,
        name,
        description,
        effective_date: ActiveValue::NotSet,
        status,
        created_by: ActiveValue::NotSet,
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::xboms_service::create_xbom(&db, &active_model).await {
        Ok(xbom) => Ok(HttpResponse::Created().json(json!({"status": "success", "data": xbom}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to create XBOM: {}", e)}))),
    }
}

async fn update_xbom(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::xboms::{ActiveModel, XbomStatus};
    use std::str::FromStr;
    let id = *path;
    let data = body.into_inner();
    let now = Utc::now().naive_utc();

    // An explicit `null` unlinks the BOM from its asset; an absent key leaves it
    // untouched. `as_i64()` alone reports None for both, so the key's presence
    // has to be checked first.
    let asset_id: ActiveValue<Option<i32>> = match data.get("asset_id") {
        None => ActiveValue::NotSet,
        Some(serde_json::Value::Null) => ActiveValue::Set(None),
        Some(v) => ActiveValue::Set(v.as_i64().map(|n| n as i32)),
    };
    // Claiming an asset another BOM owns is a conflict. `null` (detach) and an
    // absent key both skip this — neither takes a BOM away from an asset.
    if let Some(n) = data.get("asset_id").and_then(|v| v.as_i64()) {
        if let Some(msg) = asset_claim_conflict(&db, n as i32, Some(id)).await {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({"status": "error", "message": msg})));
        }
    }
    let product_id: ActiveValue<Option<i32>> = data.get("product_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let version: ActiveValue<String> = data.get("version").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<XbomStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| XbomStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);
    // Same rule as create, but an absent key still means "unchanged".
    let name: ActiveValue<String> = match data.get("name").and_then(|v| v.as_str()).map(str::trim) {
        None => ActiveValue::NotSet,
        Some("") => return Ok(HttpResponse::UnprocessableEntity().json(json!({"status": "error", "message": "XBOM name cannot be blank"}))),
        Some(s) => ActiveValue::Set(s.to_string()),
    };

    let active_model = ActiveModel {
        id: ActiveValue::Set(id),
        asset_id,
        product_id,
        version,
        name,
        description,
        effective_date: ActiveValue::NotSet,
        status,
        created_by: ActiveValue::NotSet,
        created_at: ActiveValue::NotSet,
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::xboms_service::update_xbom(&db, id, &active_model).await {
        Ok(Some(xbom)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": xbom}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to update XBOM: {}", e)}))),
    }
}

async fn delete_xbom(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::xboms_service::delete_xbom(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({"status": "success"}))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to delete XBOM: {}", e)}))),
    }
}
