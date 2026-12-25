use actix_web::{web, HttpResponse, Result, HttpRequest, http::header};
use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{ActiveValue, DatabaseConnection, Iterable};
use serde_json::json;
use std::str::FromStr;
use crate::models::assets::{ActiveModel, AssetStatus, ProcurementType};

/**
Maximum accepted JSON body for asset create/update. The Add-Asset wizard
uploads CAD drawings as base64 inside the JSON payload, so these routes
need a far larger limit than actix's default 256 KiB. The wizard caps
uploads at 10 MiB of binary, which inflates to ~13.7 MiB once base64
(-encoded), so the body limit allows ~14 MiB.
*/
const MAX_ASSET_PAYLOAD: usize = 14 * 1024 * 1024; // 14 MiB

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/assets", web::get().to(get_assets))
        // POST/PUT carry base64 CAD drawings -> raise the JSON body limit.
        .service(
            web::resource("/api/assets")
                .app_data(web::JsonConfig::default().limit(MAX_ASSET_PAYLOAD))
                .route(web::post().to(create_asset)),
        )
        .route("/api/assets/procurement-types", web::get().to(list_procurement_types))
        // Static segments MUST be registered before the "{id}" wildcard: actix matches
        // routes in registration order, so a later "/api/assets/categories" is shadowed
        // by the earlier "{id}" and the extractor fails with
        // `can not parse "categories" to a i32`.
        .route("/api/assets/categories", web::get().to(list_categories))
        .route("/api/assets/statuses", web::get().to(list_statuses))
        .route("/api/assets/{id}/drawing", web::get().to(get_asset_drawing))
        // GET/PUT/DELETE share ONE resource. Registering the same path more than once
        // (e.g. `.route("{id}", get)` plus `.service(resource("{id}").route(put))`)
        // leaves only the first registrations reachable, so a later DELETE on the same
        // path silently 405s with `allow: GET, PUT`.
        .service(
            web::resource("/api/assets/{id}")
                .app_data(web::JsonConfig::default().limit(MAX_ASSET_PAYLOAD))
                .route(web::get().to(get_asset_by_id))
                .route(web::put().to(update_asset))
                .route(web::delete().to(delete_asset)),
        );
}

async fn get_assets(db: web::Data<DatabaseConnection>, req: HttpRequest) -> Result<HttpResponse> {
    // Substring filter, case-insensitive, over asset_code and name.
    // shortcut: filters in memory after the fetch — move to ILIKE in SQL when
    // the assets table outgrows what a single response should carry.
    let q = query_param(&req, "q").map(|s| s.to_lowercase());
    match crate::services::assets_service::get_all_assets(&db).await {
        Ok(assets) => {
            let assets: Vec<_> = assets
                .into_iter()
                .filter(|a| match &q {
                    None => true,
                    Some(q) => {
                        a.asset_code.to_lowercase().contains(q) || a.name.to_lowercase().contains(q)
                    }
                })
                .collect();
            // Asset id -> (bom id, bom name): the Assets list marks claimed assets
            // with a violet icon and its tooltip names the BOM. An xboms failure
            // degrades to "no icons" rather than failing the whole list.
            let bom_map: std::collections::HashMap<i32, (i32, String)> = crate::services::xboms_service::get_all_xboms(&db)
                .await
                .map(|boms| boms.into_iter().filter_map(|b| b.asset_id.map(|id| (id, (b.id, b.name.clone())))).collect())
                .unwrap_or_default();
            // Asset value (BOM roll-up or purchased unit cost) for the list chip;
            // degrades to no chips rather than failing the whole list.
            let values = crate::services::xboms_service::asset_values(&db).await.unwrap_or_default();
            // available=1 drops the assets a BOM already owns — the pool the BOM
            // edit page's subject picker offers. Same map that drives `hasBom`.
            let assets: Vec<_> = if query_param(&req, "available").is_some_and(|s| s == "1") {
                assets.into_iter().filter(|a| !bom_map.contains_key(&a.id)).collect()
            } else {
                assets
            };
            let mut data: serde_json::Value = serde_json::to_value(assets).unwrap_or_default();
            if let Some(arr) = data.as_array_mut() {
                for item in arr.iter_mut() {
                    if let Some(obj) = item.as_object_mut() {
                        if let Some(raw_status) = obj.get("status").and_then(|s| s.as_str()) {
                            let owned_status: String = raw_status.to_string();
                            let owned_label = crate::models::assets::status_label(&owned_status);
                            obj.insert("statusKey".to_string(), json!(owned_status));
                            obj.insert("status".to_string(), json!(owned_label));
                            // Short bubble label — backend-owned so frontend can't drift.
                            obj.insert("statusShort".to_string(), json!(crate::models::assets::status_short(&owned_status)));
                        }
                        if let Some(cat) = obj.get("category").and_then(|c| c.as_str()) {
                            obj.insert("categoryShort".to_string(), json!(crate::models::assets::category_short(cat)));
                        }
                        // Rename snake_case DB columns to camelCase for the frontend
                        if let Some(val) = obj.remove("asset_code") { obj.insert("assetCode".to_string(), val); }
                        if let Some(val) = obj.remove("created_at") { obj.insert("createdAt".to_string(), val); }
                        if let Some(val) = obj.remove("updated_at") { obj.insert("updatedAt".to_string(), val); }
                        obj.remove("description");
                        obj.remove("dimensions");
                        obj.remove("weight");
                        obj.remove("product_id");
                        // Map unit_of_measure_id to camelCase for the frontend dropdown
                        if let Some(val) = obj.remove("unit_of_measure_id") { obj.insert("unitOfMeasureId".to_string(), val); }
                        if let Some(val) = obj.remove("procurement_type") { obj.insert("procurementType".to_string(), val); }
                        // Add-Asset wizard fields (cad_drawing itself is skipped at serialize time)
                        if let Some(val) = obj.remove("cad_drawing_filename") { obj.insert("cadDrawingFilename".to_string(), val); }
                        if let Some(val) = obj.remove("unit_cost") { obj.insert("unitCost".to_string(), val); }
                        if let Some(val) = obj.remove("product_url") { obj.insert("productUrl".to_string(), val); }
                        // Equipment tag (fix 2026-12-18); writable via POST/PUT since spec 2026-12-24.
                        if let Some(val) = obj.remove("is_equipment") { obj.insert("isEquipment".to_string(), val); }
                        // Drives the violet BOM icon and its tooltip on the Assets list.
                        let asset_id = obj.get("id").and_then(|v| v.as_i64()).map(|v| v as i32);
                        obj.insert("hasBom".to_string(), json!(asset_id.is_some_and(|i| bom_map.contains_key(&i))));
                        // camelCase like the rest of this payload; null until claimed.
                        let owned = asset_id.and_then(|i| bom_map.get(&i));
                        obj.insert("bomId".to_string(), json!(owned.map(|(id, _)| id)));
                        obj.insert("bomName".to_string(), json!(owned.map(|(_, name)| name)));
                        if let Some(val) = asset_id.and_then(|i| values.get(&i)) {
                            obj.insert("rolledUpCost".to_string(), serde_json::to_value(val.total).unwrap_or_default());
                            obj.insert("unpricedCount".to_string(), json!(val.unpriced_count));
                        }
                    }
                }
            }
            Ok(HttpResponse::Ok().json(json!({"status": "success", "data": data})))
        }
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch assets: {}", e)})))
    }
}

async fn get_asset_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    let id = *path;
    let values = crate::services::xboms_service::asset_values(&db).await.unwrap_or_default();
    match crate::services::assets_service::get_asset_by_id(&db, id).await {
        Ok(Some(asset)) => {
            let mut data = serde_json::to_value(asset).unwrap_or_default();
            if let Some(obj) = data.as_object_mut() {
                if let Some(raw_status) = obj.get("status").and_then(|s| s.as_str()) {
                    let owned_status: String = raw_status.to_string();
                    let owned_label = crate::models::assets::status_label(&owned_status);
                    obj.insert("statusKey".to_string(), json!(owned_status));
                    obj.insert("status".to_string(), json!(owned_label));
                }
                // Convert snake_case DB fields to camelCase for the frontend
                if let Some(val) = obj.remove("asset_code") { obj.insert("assetCode".to_string(), val); }
                if let Some(val) = obj.remove("product_id") { obj.insert("productId".to_string(), val); }
                if let Some(val) = obj.remove("category") { obj.insert("category".to_string(), val); }
                if let Some(val) = obj.remove("created_at") { obj.insert("createdAt".to_string(), val); }
                if let Some(val) = obj.remove("updated_at") { obj.insert("updatedAt".to_string(), val); }
                // Map unit_of_measure_id to camelCase for the frontend dropdown
                if let Some(val) = obj.remove("unit_of_measure_id") { obj.insert("unitOfMeasureId".to_string(), val); }
                if let Some(val) = obj.remove("procurement_type") { obj.insert("procurementType".to_string(), val); }
                if let Some(val) = obj.remove("vendor_id") { obj.insert("vendorId".to_string(), val); }
                if let Some(val) = obj.remove("version_id") { obj.insert("versionId".to_string(), val); }
                // Add-Asset wizard fields (cad_drawing itself is skipped at serialize time)
                if let Some(val) = obj.remove("cad_drawing_filename") { obj.insert("cadDrawingFilename".to_string(), val); }
                if let Some(val) = obj.remove("unit_cost") { obj.insert("unitCost".to_string(), val); }
                if let Some(val) = obj.remove("product_url") { obj.insert("productUrl".to_string(), val); }
                // Equipment tag (fix 2026-12-18); writable via POST/PUT since spec 2026-12-24.
                if let Some(val) = obj.remove("is_equipment") { obj.insert("isEquipment".to_string(), val); }
                // Asset value for the Edit-Asset panel; omitted when the roll-up errs.
                if let Some(val) = values.get(&id) {
                    obj.insert("rolledUpCost".to_string(), serde_json::to_value(val.total).unwrap_or_default());
                    obj.insert("unpricedCount".to_string(), json!(val.unpriced_count));
                }
            }
            Ok(HttpResponse::Ok().json(json!({"status": "success", "data": data})))
        }
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Asset not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch asset: {}", e)})))
    }
}

/**
GET /api/assets/{id}/drawing -- streams the stored CAD drawing binary.
The blob is excluded from the regular JSON responses; this is the only way
to download it. 404 when the asset or its drawing does not exist.
*/
async fn get_asset_drawing(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::assets_service::get_asset_drawing(&db, *path).await {
        Ok(Some((bytes, filename))) => Ok(HttpResponse::Ok()
            .content_type("application/octet-stream")
            .append_header((header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", filename)))
            .body(bytes)),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "No drawing found for this asset"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch asset drawing: {}", e)}))),
    }
}

/**
Decodes a base64 CAD drawing payload. Accepts either bare base64 or a
`data:...;base64,` data-URL (the frontend reads files with FileReader).
Null/empty values decode to None so optional uploads stay optional.
*/
fn parse_cad_drawing(value: Option<&serde_json::Value>) -> Result<Option<Vec<u8>>, actix_web::Error> {
    let s = match value.and_then(|v| v.as_str()) {
        Some(s) => s,
        None => return Ok(None),
    };
    if s.trim().is_empty() {
        return Ok(None);
    }
    // Tolerate a full data URL by keeping only the part after the first comma.
    let b64 = s.split_once(',').map(|(_, rest)| rest).unwrap_or(s);
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map(Some)
        .map_err(|_| actix_web::error::ErrorBadRequest("cadDrawing is not valid base64"))
}

/**
Parses `unitCost` from a JSON number or numeric string (e.g. "12.99").
*/
fn parse_unit_cost(value: Option<&serde_json::Value>) -> Result<Option<Decimal>, actix_web::Error> {
    match value {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(v) => {
            if let Some(s) = v.as_str() {
                let t = s.trim();
                if t.is_empty() {
                    return Ok(None);
                }
                Decimal::from_str(t)
                    .map(Some)
                    .map_err(|_| actix_web::error::ErrorBadRequest("unitCost is not a valid decimal"))
            } else if let Some(f) = v.as_f64() {
                Decimal::try_from(f)
                    .map(Some)
                    .map_err(|_| actix_web::error::ErrorBadRequest("unitCost is not a valid decimal"))
            } else {
                Err(actix_web::error::ErrorBadRequest("unitCost must be a number or numeric string"))
            }
        }
    }
}

/**
Validates the pasted vendor product link; empty values become None.
*/
fn parse_product_url(value: Option<&serde_json::Value>) -> Result<Option<String>, actix_web::Error> {
    match value.and_then(|v| v.as_str()).map(str::trim) {
        None | Some("") => Ok(None),
        Some(u) => {
            if u.starts_with("http://") || u.starts_with("https://") {
                Ok(Some(u.to_string()))
            } else {
                Err(actix_web::error::ErrorBadRequest(
                    "productUrl must start with http:// or https://",
                ))
            }
        }
    }
}

/**
A Buy asset's lifecycle starts at Order and Serialization / Planned
Scheduled, so its category and status are pinned. Returns Some(message) when
the payload contradicts that pairing.

`strict` is true on create, where `create_asset` has already filled the Buy
pair in for any omitted field — so a violation here means the payload named
a different one outright. It is false on update, where a `NotSet` field
leaves the stored value alone, so omitting category is not a violation.
*/
fn buy_pairing_error(
    procurement_type: &ActiveValue<ProcurementType>,
    category: &ActiveValue<Option<String>>,
    status: &ActiveValue<AssetStatus>,
    strict: bool,
) -> Option<String> {
    if !matches!(procurement_type, ActiveValue::Set(ProcurementType::Buy)) {
        return None;
    }
    let category_ok = match category {
        ActiveValue::Set(Some(c)) => c == "order_serialization",
        ActiveValue::Set(None) => false,
        // NotSet / Unchanged: the stored value stands, so nothing to contradict.
        _ => !strict,
    };
    let status_ok = match status {
        ActiveValue::Set(s) => *s == AssetStatus::PlannedScheduled,
        _ => !strict,
    };
    (!category_ok || !status_ok).then(|| {
        "Buy assets must use category 'order_serialization' and status 'planned_scheduled'".to_string()
    })
}

async fn create_asset(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    let asset_data = body.into_inner();
    let now = Utc::now().naive_utc();

    let asset_code = asset_data["asset_code"].as_str().unwrap_or("").to_string();
    let name = asset_data["name"].as_str().unwrap_or("").to_string();

    // A Buy asset's lifecycle starts in ordering, not design, so its category
    // and status are pinned. Omitting them fills the pair in; supplying a
    // different one is still a 422 (see buy_pairing_error below).
    let is_buy = asset_data
        .get("procurement_type")
        .or_else(|| asset_data.get("procurementType"))
        .and_then(|v| v.as_str())
        .is_some_and(|s| s == "buy");

    let default_status = if is_buy { AssetStatus::PlannedScheduled } else { AssetStatus::DesignDraft };
    let status: ActiveValue<AssetStatus> = asset_data.get("status").or_else(|| asset_data.get("statusKey")).and_then(|v| v.as_str()).and_then(|s| AssetStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::Set(default_status));

    // Accept both camelCase (frontend) and snake_case (backend) keys
    let product_id: ActiveValue<Option<i32>> = asset_data.get("product_id").or_else(|| asset_data.get("productId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = asset_data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let category: ActiveValue<Option<String>> = asset_data.get("category").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or_else(|| if is_buy { ActiveValue::Set(Some("order_serialization".to_string())) } else { ActiveValue::NotSet });
    let unit_of_measure_id: ActiveValue<i32> = asset_data.get("unitOfMeasureId").or_else(|| asset_data.get("unit_of_measure_id")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(v as i32)).ok_or_else(|| actix_web::error::ErrorBadRequest("unit_of_measure_id is required"))?;
    let weight: ActiveValue<Option<Decimal>> = asset_data.get("weight").and_then(|v| v.as_str()).and_then(|s| Decimal::from_str(s).ok()).map(|v| ActiveValue::Set(Some(v))).unwrap_or(ActiveValue::NotSet);

    let dimensions: ActiveValue<Option<String>> = asset_data.get("dimensions").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let procurement_type: ActiveValue<ProcurementType> = asset_data.get("procurement_type").or_else(|| asset_data.get("procurementType")).and_then(|v| v.as_str()).and_then(|s| ProcurementType::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::Set(ProcurementType::Make));
    let vendor_id: ActiveValue<Option<i32>> = asset_data.get("vendor_id").or_else(|| asset_data.get("vendorId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let version_id: ActiveValue<Option<i32>> = asset_data.get("version_id").or_else(|| asset_data.get("versionId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);

    // Add-Asset wizard fields (Make: CAD drawing; Buy: cost + product link)
    let cad_drawing: ActiveValue<Option<Vec<u8>>> = match parse_cad_drawing(asset_data.get("cadDrawing").or_else(|| asset_data.get("cad_drawing")))? {
        Some(bytes) => ActiveValue::Set(Some(bytes)),
        None => ActiveValue::NotSet,
    };
    let cad_drawing_filename: ActiveValue<Option<String>> = asset_data.get("cadDrawingFilename").or_else(|| asset_data.get("cad_drawing_filename")).and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let unit_cost: ActiveValue<Option<Decimal>> = match parse_unit_cost(asset_data.get("unitCost").or_else(|| asset_data.get("unit_cost")))? {
        Some(c) => ActiveValue::Set(Some(c)),
        None => ActiveValue::NotSet,
    };
    let product_url: ActiveValue<Option<String>> = match parse_product_url(asset_data.get("productUrl").or_else(|| asset_data.get("product_url")))? {
        Some(u) => ActiveValue::Set(Some(u)),
        None => ActiveValue::NotSet,
    };
    // Accepted from the body since spec 2026-12-24 (decision 6): a machine type
    // outside the 31 seeded ones can now be registered, then given instances on
    // the Equipment page. Absent key keeps the column default (false).
    let is_equipment: ActiveValue<bool> = asset_data.get("is_equipment").or_else(|| asset_data.get("isEquipment")).and_then(|v| v.as_bool()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);

    // Validate conditional: Buy/Outsource requires vendor_id. A missing key
    // parses to NotSet and an explicit null to Set(None) — both are violations
    // on create (the old check only caught the explicit-null case).
    if matches!(&procurement_type, ActiveValue::Set(ref pt) if *pt == ProcurementType::Buy || *pt == ProcurementType::Outsource) {
        let vendor_missing = matches!(vendor_id, ActiveValue::NotSet) || matches!(vendor_id, ActiveValue::Set(None));
        if vendor_missing {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({"status": "error", "message": "vendor_id is required when procurement_type is Buy or Outsource"})));
        }
    }

    if let Some(msg) = buy_pairing_error(&procurement_type, &category, &status, true) {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({"status": "error", "message": msg})));
    }

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        asset_code: ActiveValue::Set(asset_code),
        name: ActiveValue::Set(name),
        product_id,
        description,
        category,
        unit_of_measure_id,
        weight,
        dimensions,
        status,
        procurement_type,
        vendor_id,
        version_id,
        cad_drawing,
        cad_drawing_filename,
        unit_cost,
        product_url,
        is_equipment,
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::assets_service::create_asset(&db, &active_model).await {
        Ok(asset) => Ok(HttpResponse::Created().json(json!({"status": "success", "data": asset}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to create asset: {}", e)}))),
    }
}

/**
GET /api/assets/categories -- returns the 3 asset categories for the frontend dropdown.
*/
async fn list_categories() -> HttpResponse {
    let data: Vec<serde_json::Value> = crate::models::assets::categories()
        .into_iter()
        .map(|(key, label)| json!({ "key": key, "label": label }))
        .collect();
    HttpResponse::Ok().json(json!({ "status": "success", "data": data }))
}

/**
GET /api/assets/statuses?category=<key> -- returns statuses scoped to the selected category.
*/
async fn list_statuses(req: HttpRequest) -> HttpResponse {
    let category: Option<String> = req.query_string()
        .split('&')
        .find(|p| p.starts_with("category="))
        .map(|p| p.splitn(2, '=').nth(1).unwrap_or(""))
        .map(|s| urldecode_str(s))
        .filter(|s| !s.is_empty());
    let statuses: Vec<serde_json::Value> = crate::models::assets::statuses_for_category(
        category.as_deref().unwrap_or("")
    )
    .into_iter()
    .map(|(key, _label)| {
        let display_label = crate::models::assets::status_label(&key);
        json!({ "key": key, "label": display_label })
    })
    .collect();
    HttpResponse::Ok().json(json!({ "status": "success", "data": statuses }))
}

/**
GET /api/assets/procurement-types -- returns the 3 procurement types for the frontend dropdown.
*/
async fn list_procurement_types() -> HttpResponse {
    let data: Vec<serde_json::Value> = ProcurementType::iter()
        .map(|pt| json!({ "key": pt.to_string(), "label": pt.label() }))
        .collect();
    HttpResponse::Ok().json(json!({ "status": "success", "data": data }))
}

/**
Reads one query-string parameter, percent-decoding it. None when the key is
absent or its value is empty.
*/
pub(crate) fn query_param(req: &HttpRequest, key: &str) -> Option<String> {
    req.query_string()
        .split('&')
        .find_map(|pair| {
            let mut parts = pair.splitn(2, '=');
            match (parts.next(), parts.next()) {
                (Some(k), Some(v)) if k == key => Some(urldecode_str(v)),
                _ => None,
            }
        })
        .filter(|s| !s.is_empty())
}

fn urldecode_str(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.bytes();
    while let Some(b) = chars.next() {
        if b == b'%' {
            let h1 = chars.next().unwrap_or(b'0');
            let h2 = chars.next().unwrap_or(b'0');
            let hex = [h1, h2];
            let val = hex.iter().fold(0u8, |acc, &hb| {
                let digit = match hb {
                    b'0'..=b'9' => hb - b'0',
                    b'a'..=b'f' => hb - b'a' + 10,
                    b'A'..=b'F' => hb - b'A' + 10,
                    _ => 0,
                };
                acc * 16 + digit
            });
            result.push(val as char);
        } else if b == b'+' {
            result.push(' ');
        } else {
            result.push(b as char);
        }
    }
    result
}

async fn update_asset(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    let id = *path;
    let asset_data = body.into_inner();
    let now = Utc::now().naive_utc();

    let asset_code = asset_data["asset_code"].as_str().unwrap_or("").to_string();
    let name = asset_data["name"].as_str().unwrap_or("").to_string();
    let status: ActiveValue<AssetStatus> = asset_data.get("status").or_else(|| asset_data.get("statusKey")).and_then(|v| v.as_str()).and_then(|s| AssetStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);

    // Accept both camelCase (frontend) and snake_case (backend) keys
    let product_id: ActiveValue<Option<i32>> = asset_data.get("product_id").or_else(|| asset_data.get("productId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = asset_data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let category: ActiveValue<Option<String>> = asset_data.get("category").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let unit_of_measure_id: ActiveValue<i32> = asset_data.get("unitOfMeasureId").or_else(|| asset_data.get("unit_of_measure_id")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(v as i32)).unwrap_or(ActiveValue::NotSet);
    let weight: ActiveValue<Option<Decimal>> = asset_data.get("weight").and_then(|v| v.as_str()).and_then(|s| Decimal::from_str(s).ok()).map(|v| ActiveValue::Set(Some(v))).unwrap_or(ActiveValue::NotSet);

    let dimensions: ActiveValue<Option<String>> = asset_data.get("dimensions").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let procurement_type: ActiveValue<ProcurementType> = asset_data.get("procurement_type").or_else(|| asset_data.get("procurementType")).and_then(|v| v.as_str()).and_then(|s| ProcurementType::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);
    let vendor_id: ActiveValue<Option<i32>> = asset_data.get("vendor_id").or_else(|| asset_data.get("vendorId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let version_id: ActiveValue<Option<i32>> = asset_data.get("version_id").or_else(|| asset_data.get("versionId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);

    // Add-Asset wizard fields (Make: CAD drawing; Buy: cost + product link)
    let cad_drawing: ActiveValue<Option<Vec<u8>>> = match parse_cad_drawing(asset_data.get("cadDrawing").or_else(|| asset_data.get("cad_drawing")))? {
        Some(bytes) => ActiveValue::Set(Some(bytes)),
        None => ActiveValue::NotSet,
    };
    let cad_drawing_filename: ActiveValue<Option<String>> = asset_data.get("cadDrawingFilename").or_else(|| asset_data.get("cad_drawing_filename")).and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let unit_cost: ActiveValue<Option<Decimal>> = match parse_unit_cost(asset_data.get("unitCost").or_else(|| asset_data.get("unit_cost")))? {
        Some(c) => ActiveValue::Set(Some(c)),
        None => ActiveValue::NotSet,
    };
    let product_url: ActiveValue<Option<String>> = match parse_product_url(asset_data.get("productUrl").or_else(|| asset_data.get("product_url")))? {
        Some(u) => ActiveValue::Set(Some(u)),
        None => ActiveValue::NotSet,
    };

    // Shop-equipment tag; see the note in create_asset. An omitted key leaves it
    // stored as-is, so Edit-Asset can flip it without resending the whole row.
    let is_equipment: ActiveValue<bool> = asset_data.get("is_equipment").or_else(|| asset_data.get("isEquipment")).and_then(|v| v.as_bool()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);

    // Validate conditional: Buy/Outsource requires vendor_id
    if matches!(&procurement_type, ActiveValue::Set(ref pt) if *pt == ProcurementType::Buy || *pt == ProcurementType::Outsource) {
        if matches!(&vendor_id, ActiveValue::Set(None)) {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({"status": "error", "message": "vendor_id is required when procurement_type is Buy or Outsource"})));
        }
    }

    // Not strict: an update that omits category/status leaves them stored as-is.
    if let Some(msg) = buy_pairing_error(&procurement_type, &category, &status, false) {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({"status": "error", "message": msg})));
    }

    // A BOM is no longer required to save: the Add-Asset wizard lets a Make asset
    // skip one and gives Buy assets no BOM step at all, so blocking the save here
    // was stricter than the rest of the app. Edit-Asset now advises instead (see
    // the BomPanel's "no BOM linked" notice).

    let active_model = ActiveModel {
        id: ActiveValue::Set(id),
        asset_code: ActiveValue::Set(asset_code),
        name: ActiveValue::Set(name),
        product_id,
        description,
        category,
        unit_of_measure_id,
        weight,
        dimensions,
        status,
        procurement_type,
        vendor_id,
        version_id,
        cad_drawing,
        cad_drawing_filename,
        unit_cost,
        product_url,
        is_equipment,
        created_at: ActiveValue::NotSet,
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::assets_service::update_asset(&db, id, &active_model).await {
        Ok(Some(updated)) => {
            let mut data = serde_json::to_value(updated).unwrap_or_default();
            if let Some(obj) = data.as_object_mut() {
                if let Some(raw_status) = obj.get("status").and_then(|s| s.as_str()) {
                    let owned_status: String = raw_status.to_string();
                    let owned_label = crate::models::assets::status_label(&owned_status);
                    obj.insert("statusKey".to_string(), json!(owned_status));
                    obj.insert("status".to_string(), json!(owned_label));
                }
            }
            if let Some(obj) = data.as_object_mut() {
                if let Some(val) = obj.remove("asset_code") { obj.insert("assetCode".to_string(), val); }
                if let Some(val) = obj.remove("product_id") { obj.insert("productId".to_string(), val); }
                if let Some(val) = obj.remove("category") { obj.insert("category".to_string(), val); }
                if let Some(val) = obj.remove("created_at") { obj.insert("createdAt".to_string(), val); }
                if let Some(val) = obj.remove("updated_at") { obj.insert("updatedAt".to_string(), val); }
                if let Some(val) = obj.remove("unit_of_measure_id") { obj.insert("unitOfMeasureId".to_string(), val); }
                if let Some(val) = obj.remove("procurement_type") { obj.insert("procurementType".to_string(), val); }
                if let Some(val) = obj.remove("vendor_id") { obj.insert("vendorId".to_string(), val); }
                if let Some(val) = obj.remove("version_id") { obj.insert("versionId".to_string(), val); }
                // Add-Asset wizard fields (cad_drawing itself is skipped at serialize time)
                if let Some(val) = obj.remove("cad_drawing_filename") { obj.insert("cadDrawingFilename".to_string(), val); }
                if let Some(val) = obj.remove("unit_cost") { obj.insert("unitCost".to_string(), val); }
                if let Some(val) = obj.remove("product_url") { obj.insert("productUrl".to_string(), val); }
                // Equipment tag (fix 2026-12-18); writable via POST/PUT since spec 2026-12-24.
                if let Some(val) = obj.remove("is_equipment") { obj.insert("isEquipment".to_string(), val); }
            }
            Ok(HttpResponse::Ok().json(json!({"status": "success", "data": data})))
        }
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Asset not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to update asset: {}", e)}))),
    }
}

/**
DELETE /api/assets/{id} -- deletes an asset by ID.
*/
async fn delete_asset(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::assets_service::delete_asset(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({"status": "success"}))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Asset not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to delete asset: {}", e)}))),
    }
}
