use actix_web::{web, HttpResponse, Result};
use sea_orm::{ActiveValue, DatabaseConnection};
use serde_json::json;
use std::str::FromStr;

use crate::models::work_instructions::WorkInstructionStatus;
use crate::models::work_orders::{ActiveModel, WorkOrderStatus};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work-orders", web::get().to(get_work_orders))
        .route("/work-orders/{id}", web::get().to(get_work_order_by_id))
        .route("/api/work-orders", web::get().to(get_work_orders))
        .route("/api/work-orders/{id}", web::get().to(get_work_order_by_id))
        .route("/work-orders", web::post().to(create_work_order))
        .route("/api/work-orders", web::post().to(create_work_order))
        .route("/work-orders/{id}", web::put().to(update_work_order))
        .route("/api/work-orders/{id}", web::put().to(update_work_order));
}

async fn get_work_orders(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::work_orders_service::get_all_work_orders(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": items,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work orders: {e}"),
        }))),
    }
}

async fn get_work_order_by_id(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
) -> Result<HttpResponse> {
    match crate::services::work_orders_service::get_work_order_by_id(&db, path.into_inner()).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": item,
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work order not found",
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work order: {e}"),
        }))),
    }
}

/**
Creates a work order for the board's "New Work-Order" form.

`asset_id` and a positive `quantity` are required (readable 422s, never a
driver-string 500 from the FK); `priority` defaults to `"medium"`; the
status is forced to `todo` because new cards land in the first lane (spec
2026-12-19). `work_order_number` continues the `WO-###` sequence unless the
body supplies one.
*/
async fn create_work_order(
    db: web::Data<DatabaseConnection>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    let wo_data = body.into_inner();

    let asset_id = match wo_data
        .get("asset_id")
        .or_else(|| wo_data.get("assetId"))
        .and_then(|v| v.as_i64())
    {
        Some(id) => id as i32,
        None => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "asset_id is required",
            })))
        }
    };
    match crate::services::assets_service::get_asset_by_id(&db, asset_id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": format!("asset {asset_id} not found"),
            })))
        }
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Failed to load asset: {e}"),
            })))
        }
    }

    // Accepts a JSON number or a numeric string; must be positive.
    let quantity = wo_data.get("quantity").and_then(|v| {
        v.as_str()
            .and_then(|s| rust_decimal::Decimal::from_str(s).ok())
            .or_else(|| v.as_f64().and_then(|f| rust_decimal::Decimal::try_from(f).ok()))
    });
    let quantity = match quantity {
        Some(q) if q.is_sign_positive() && !q.is_zero() => q,
        _ => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "quantity must be a positive number",
            })))
        }
    };

    let existing =
        crate::services::work_orders_service::get_all_work_orders(&db).await.unwrap_or_default();
    let next = existing
        .iter()
        .filter_map(|w| {
            w.work_order_number
                .strip_prefix("WO-")
                .and_then(|s| s.parse::<i32>().ok())
        })
        .max()
        .map(|m| m + 1)
        .unwrap_or(1);
    let work_order_number = wo_data
        .get("work_order_number")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("WO-{next:03}"));

    let priority = wo_data
        .get("priority")
        .and_then(|v| v.as_str())
        .unwrap_or("medium")
        .to_string();
    let notes = wo_data
        .get("notes")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let now = chrono::Utc::now().naive_utc();
    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        work_order_number: ActiveValue::Set(work_order_number),
        work_instruction_id: ActiveValue::NotSet,
        work_center_id: ActiveValue::NotSet,
        product_id: ActiveValue::NotSet,
        asset_id: ActiveValue::Set(Some(asset_id)),
        quantity: ActiveValue::Set(quantity),
        priority: ActiveValue::Set(priority),
        status: ActiveValue::Set(WorkOrderStatus::Todo),
        planned_start_date: ActiveValue::NotSet,
        planned_end_date: ActiveValue::NotSet,
        actual_start_date: ActiveValue::NotSet,
        actual_end_date: ActiveValue::NotSet,
        assigned_to: ActiveValue::NotSet,
        notes: ActiveValue::Set(notes),
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::work_orders_service::create_work_order(&db, &active_model).await {
        Ok(created) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": created,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create work order: {e}"),
        }))),
    }
}

/**
Moves a card across lanes — the board drag is a status-only PUT.

The service applies only `ActiveValue::Set` fields, so a status-only body
is safe; a status the enum does not know is a readable 422, not a silent
no-op; an unknown id is a 404.
*/
async fn update_work_order(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    let wo_data = body.into_inner();

    let status: ActiveValue<WorkOrderStatus> =
        match wo_data.get("status").and_then(|v| v.as_str()) {
            Some(s) => match WorkOrderStatus::from_str(s) {
                Ok(st) => ActiveValue::Set(st),
                Err(_) => {
                    return Ok(HttpResponse::UnprocessableEntity().json(json!({
                        "status": "error",
                        "message": format!("unknown status '{s}'"),
                    })))
                }
            },
            None => ActiveValue::NotSet,
        };

    let id = path.into_inner();

    // ToDo → In Progress gate (spec 2026-12-19): production cannot start until
    // the attached work instructions are all approved or active. Only moves
    // *from* ToDo are gated; other lanes move freely.
    if matches!(status, ActiveValue::Set(WorkOrderStatus::InProgress)) {
        let current =
            match crate::services::work_orders_service::get_work_order_by_id(&db, id).await {
                Ok(c) => c,
                Err(e) => {
                    return Ok(HttpResponse::InternalServerError().json(json!({
                        "status": "error",
                        "message": format!("Failed to load work order: {e}"),
                    })))
                }
            };
        if let Some(current) = current {
            if current.status == WorkOrderStatus::Todo {
                let attached = match crate::services::work_instructions_service::get_work_instructions_for_work_order(&db, id).await {
                    Ok(a) => a,
                    Err(e) => {
                        return Ok(HttpResponse::InternalServerError().json(json!({
                            "status": "error",
                            "message": format!("Failed to load work instructions: {e}"),
                        })))
                    }
                };
                if attached.is_empty() {
                    return Ok(HttpResponse::UnprocessableEntity().json(json!({
                        "status": "error",
                        "message": "work instructions must be approved before moving to In Progress: none are attached",
                    })));
                }
                let unapproved: Vec<String> = attached
                    .iter()
                    .filter(|i| {
                        !matches!(
                            i.status,
                            WorkInstructionStatus::Approved | WorkInstructionStatus::Active
                        )
                    })
                    .map(|i| format!("#{} {}", i.id, i.status))
                    .collect();
                if !unapproved.is_empty() {
                    return Ok(HttpResponse::UnprocessableEntity().json(json!({
                        "status": "error",
                        "message": format!(
                            "work instructions must be approved before moving to In Progress: unapproved {}",
                            unapproved.join(", ")
                        ),
                    })));
                }
            }
        }
    }

    let active_model = ActiveModel {
        id: ActiveValue::Set(id),
        status,
        ..Default::default()
    };

    match crate::services::work_orders_service::update_work_order(&db, id, &active_model).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": item,
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work order not found",
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update work order: {e}"),
        }))),
    }
}
