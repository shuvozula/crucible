use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

/// Registers the tools registry routes under both the bare and `/api` prefixes,
/// matching the house convention (spec 2026-12-20, Settings → Tools).
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/tools", web::get().to(get_tools))
        .route("/api/tools", web::get().to(get_tools))
        .route("/tools", web::post().to(create_tool))
        .route("/api/tools", web::post().to(create_tool));
}

/**
Lists the tool instances, each with its tool-type (asset) name joined in.

The rows are seeded from the work-instruction steps' own `required_tools`
text (`d20261220_037`) — one instance per mentioning center — so the
instruction page resolves each tool bubble to the instance in the step's
center client-side; at registry size no filters or per-id endpoint are needed.
*/
async fn get_tools(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::tools_service::get_all_tools(&db).await {
        Ok(tools) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": tools,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to load tools: {e}"),
        }))),
    }
}

/**
Creates a tool instance. Body: `{name, description?, work_center_id?}` — the
name find-or-creates the tool-type asset, an absent or null location means
Unassigned, and the serial number is generated server-side (never accepted
from the client). Validation at the trust boundary: blank name and unknown
center 422. The same name twice is legal — two instances of one type.
*/
async fn create_tool(
    db: web::Data<DatabaseConnection>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    let data = body.into_inner();
    let name = data
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let Some(name) = name else {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({
            "status": "error",
            "message": "name is required",
        })));
    };
    let description = data
        .get("description")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let work_center_id = data
        .get("work_center_id")
        .and_then(|v| v.as_i64())
        .map(|id| id as i32);
    if let Some(wc_id) = work_center_id {
        match crate::services::work_centers_service::get_work_center_by_id(&db, wc_id).await {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Ok(HttpResponse::UnprocessableEntity().json(json!({
                    "status": "error",
                    "message": format!("work center {wc_id} not found"),
                })));
            }
            Err(e) => {
                return Ok(HttpResponse::InternalServerError().json(json!({
                    "status": "error",
                    "message": format!("Failed to check work center: {e}"),
                })));
            }
        }
    }
    match crate::services::tools_service::create_tool(&db, name, description, work_center_id).await {
        Ok(tool) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": tool,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create tool: {e}"),
        }))),
    }
}