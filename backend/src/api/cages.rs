use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/cages", web::get().to(get_cages))
        .route("/api/cages", web::post().to(create_cage))
        .route("/api/cages/{id}", web::get().to(get_cage_by_id))
        .route("/api/cages/{id}", web::put().to(update_cage))
        .route("/api/cages/{id}", web::delete().to(delete_cage));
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

/// A floor-plan coordinate (`m20261213_023`): absent → `None` (keep the stored
/// value on a PUT, insert NULL on a POST), explicit `null` → `Some(None)`
/// (clear back to auto-layout), a number → `Some(Some(v))`, rounded — the
/// canvas snaps positions to integers. Anything else is a readable error,
/// never a silent ignore.
fn parse_pos(data: &serde_json::Value, field: &str) -> std::result::Result<Option<Option<i32>>, String> {
    match data.get(field) {
        None => Ok(None),
        Some(serde_json::Value::Null) => Ok(Some(None)),
        Some(v) => v
            .as_f64()
            .filter(|f| f.is_finite())
            .map(|f| Some(Some(f.round() as i32)))
            .ok_or_else(|| format!("{field} must be a number")),
    }
}

async fn get_cages(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::cage_service::get_all_cages(&db).await {
        Ok(rows) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": rows }))),
        Err(e) => Ok(server_error(&format!("Failed to fetch cages: {e}"))),
    }
}

async fn get_cage_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::cage_service::get_cage_by_id(&db, *path).await {
        Ok(Some(row)) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row }))),
        Ok(None) => Ok(not_found("Cage not found")),
        Err(e) => Ok(server_error(&format!("Failed to fetch cage: {e}"))),
    }
}

async fn create_cage(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::cages::ActiveModel;
    use sea_orm::ActiveValue;

    let data = body.into_inner();
    let (Some(code), Some(name)) = (opt_str(&data, "code"), opt_str(&data, "name")) else {
        return Ok(unprocessable("code and name are required"));
    };

    // One cage per code. Without this check uq_cages_code rejects the insert
    // with a raw `duplicate key value violates unique constraint` in a 500.
    match crate::services::cage_service::find_cage_by_code(&db, &code).await {
        Ok(Some(_)) => return Ok(unprocessable(&format!("Cage code {code} already exists"))),
        Ok(None) => {}
        Err(e) => return Ok(server_error(&format!("Failed to check cage code {code}: {e}"))),
    }

    let (pos_x, pos_y) = match (parse_pos(&data, "pos_x"), parse_pos(&data, "pos_y")) {
        (Ok(x), Ok(y)) => (x.flatten(), y.flatten()),
        (Err(e), _) | (_, Err(e)) => return Ok(unprocessable(&e)),
    };

    let now = Utc::now().naive_utc();
    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        code: ActiveValue::Set(code),
        name: ActiveValue::Set(name),
        pos_x: ActiveValue::Set(pos_x),
        pos_y: ActiveValue::Set(pos_y),
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };
    match crate::services::cage_service::create_cage(&db, &active_model).await {
        Ok(row) => Ok(HttpResponse::Created().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(server_error(&format!("Failed to create cage: {e}"))),
    }
}

/// Merge semantics: an absent field keeps its stored value — `code`/`name` are
/// NOT NULL, so "clear" is not a thing there, but a position can be cleared
/// with an explicit `null` (back to auto-layout). A supplied code is re-checked
/// for uniqueness against every *other* cage. A position-only PUT is valid —
/// the floor-plan editor's drag-save sends nothing else.
async fn update_cage(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use sea_orm::ActiveValue;

    let data = body.into_inner();
    let existing = match crate::services::cage_service::get_cage_by_id(&db, *path).await {
        Ok(Some(row)) => row,
        Ok(None) => return Ok(not_found("Cage not found")),
        Err(e) => return Ok(server_error(&format!("Failed to fetch cage: {e}"))),
    };

    let supplied_code = opt_str(&data, "code");
    let supplied_name = opt_str(&data, "name");
    let (supplied_pos_x, supplied_pos_y) = match (parse_pos(&data, "pos_x"), parse_pos(&data, "pos_y")) {
        (Ok(x), Ok(y)) => (x, y),
        (Err(e), _) | (_, Err(e)) => return Ok(unprocessable(&e)),
    };
    if supplied_code.is_none() && supplied_name.is_none() && supplied_pos_x.is_none() && supplied_pos_y.is_none() {
        return Ok(unprocessable("nothing to update: send code, name, and/or pos_x/pos_y"));
    }

    let code = match supplied_code {
        Some(code) => {
            match crate::services::cage_service::find_cage_by_code(&db, &code).await {
                Ok(Some(other)) if other.id != *path => {
                    return Ok(unprocessable(&format!("Cage code {code} already exists")));
                }
                Ok(_) => {}
                Err(e) => return Ok(server_error(&format!("Failed to check cage code {code}: {e}"))),
            }
            Some(code)
        }
        None => None,
    };

    let mut active: crate::models::cages::ActiveModel = existing.into();
    if let Some(code) = code {
        active.code = ActiveValue::Set(code);
    }
    if let Some(name) = supplied_name {
        active.name = ActiveValue::Set(name);
    }
    if let Some(v) = supplied_pos_x {
        active.pos_x = ActiveValue::Set(v);
    }
    if let Some(v) = supplied_pos_y {
        active.pos_y = ActiveValue::Set(v);
    }
    active.updated_at = ActiveValue::Set(Utc::now().naive_utc());

    // Existence was settled above; SeaORM's `update` answers Ok regardless.
    match crate::services::cage_service::update_cage(&db, &active).await {
        Ok(row) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": row }))),
        Err(e) => Ok(server_error(&format!("Failed to update cage: {e}"))),
    }
}

async fn delete_cage(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    // The FKs do the work: the cage's lots go with it (CASCADE), and assigned
    // lot records null their link (SET NULL) but keep their stock.
    match crate::services::cage_service::delete_cage(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "message": "Cage deleted" }))),
        Ok(false) => Ok(not_found("Cage not found")),
        Err(e) => Ok(server_error(&format!("Failed to delete cage: {e}"))),
    }
}
