use actix_web::{web, HttpResponse, Result};
use sea_orm::{ActiveValue, DatabaseConnection};
use serde_json::json;
use std::str::FromStr;

use crate::models::work_instructions::{ActiveModel, WorkInstructionStatus};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work-instructions", web::get().to(get_work_instructions))
        .route("/api/work-instructions", web::get().to(get_work_instructions))
        .route("/work-instructions", web::post().to(create_work_instruction))
        .route("/api/work-instructions", web::post().to(create_work_instruction))
        .route("/work-instructions/{id}", web::put().to(update_work_instruction))
        .route("/api/work-instructions/{id}", web::put().to(update_work_instruction))
        .route("/work-orders/{id}/instructions", web::post().to(attach_instruction))
        .route("/api/work-orders/{id}/instructions", web::post().to(attach_instruction))
        .route("/work-orders/{id}/instructions/{instruction_id}", web::delete().to(detach_instruction))
        .route("/api/work-orders/{id}/instructions/{instruction_id}", web::delete().to(detach_instruction))
        .route("/work-instructions/{id}/steps", web::get().to(get_work_instruction_steps))
        .route("/api/work-instructions/{id}/steps", web::get().to(get_work_instruction_steps))
        .route("/work-instructions/{id}/steps", web::post().to(create_work_instruction_step))
        .route("/api/work-instructions/{id}/steps", web::post().to(create_work_instruction_step))
        .route("/work-instruction-steps", web::get().to(get_routing_steps))
        .route("/api/work-instruction-steps", web::get().to(get_routing_steps));
}

/**
Lists the work-instruction catalog. `?work_order_id=` narrows to the
instructions attached to one work order; no filter returns everything (the
WO form pairs the attached list with the unattached remainder client-side).
*/
async fn get_work_instructions(
    db: web::Data<DatabaseConnection>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let work_order_filter = match query.get("work_order_id") {
        Some(raw) => match raw.parse::<i32>() {
            Ok(id) => Some(id),
            Err(_) => {
                return Ok(HttpResponse::UnprocessableEntity().json(json!({
                    "status": "error",
                    "message": format!("work_order_id must be an integer, got '{raw}'"),
                })))
            }
        },
        None => None,
    };

    let items = if let Some(wo_id) = work_order_filter {
        crate::services::work_instructions_service::get_work_instructions_for_work_order(&db, wo_id).await
    } else {
        crate::services::work_instructions_service::get_all_work_instructions(&db).await
    };
    match items {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": items,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work instructions: {e}"),
        }))),
    }
}

/**
Creates a standalone catalog work instruction.

`title` and `asset_id` are required (readable 422 when missing or blank) —
an instruction is based off an asset (spec 2026-12-26); an unknown asset is
also a readable 422, never a driver-string 500 from the FK. `version`
defaults to `"1.0"`; `description` and `content` are optional. Status is
forced to `draft` regardless of the body (catalog entries enter the
approval pipeline) and `work_order_id` stays null until a work order
attaches the instruction.
*/
async fn create_work_instruction(
    db: web::Data<DatabaseConnection>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    let wi_data = body.into_inner();

    let title = match wi_data.get("title").and_then(|v| v.as_str()) {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "title is required",
            })))
        }
    };

    let asset_id = match wi_data.get("asset_id").and_then(|v| v.as_i64()) {
        Some(id) => {
            let id = id as i32;
            match crate::services::assets_service::get_asset_by_id(&db, id).await {
                Ok(Some(_)) => Some(id),
                Ok(None) => {
                    return Ok(HttpResponse::UnprocessableEntity().json(json!({
                        "status": "error",
                        "message": format!("asset {id} not found"),
                    })))
                }
                Err(e) => {
                    return Ok(HttpResponse::InternalServerError().json(json!({
                        "status": "error",
                        "message": format!("Failed to load asset: {e}"),
                    })))
                }
            }
        }
        None => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "asset_id is required — an instruction is based off an asset",
            })))
        }
    };

    let version = wi_data
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0")
        .to_string();
    let description = wi_data
        .get("description")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let content = wi_data
        .get("content")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let now = chrono::Utc::now().naive_utc();
    let active_model = ActiveModel {
        title: ActiveValue::Set(title),
        version: ActiveValue::Set(version),
        description: ActiveValue::Set(description),
        content: ActiveValue::Set(content),
        asset_id: ActiveValue::Set(asset_id),
        status: ActiveValue::Set(WorkInstructionStatus::Draft),
        work_order_id: ActiveValue::Set(None),
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
        ..Default::default()
    };

    match crate::services::work_instructions_service::create_work_instruction(&db, &active_model).await {
        Ok(created) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": created,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create work instruction: {e}"),
        }))),
    }
}

/**
Attaches a catalog instruction to a work order by instruction id — the
"add work-instruction by ID" control on the WO form. An unknown work order
or instruction is a 404; an instruction already attached to any work order
is a readable 422 (one instruction belongs to one work order).
*/
async fn attach_instruction(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    let wo_id = path.into_inner();

    let instruction_id = match body.get("instruction_id").and_then(|v| v.as_i64()) {
        Some(id) => id as i32,
        None => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "instruction_id is required",
            })))
        }
    };

    match crate::services::work_orders_service::get_work_order_by_id(&db, wo_id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Ok(HttpResponse::NotFound().json(json!({
                "status": "error",
                "message": format!("work order {wo_id} not found"),
            })))
        }
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Failed to load work order: {e}"),
            })))
        }
    }

    let instruction = match crate::services::work_instructions_service::get_work_instruction_by_id(&db, instruction_id).await {
        Ok(i) => i,
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Failed to load work instruction: {e}"),
            })))
        }
    };
    let instruction = match instruction {
        Some(i) => i,
        None => {
            return Ok(HttpResponse::NotFound().json(json!({
                "status": "error",
                "message": format!("work instruction {instruction_id} not found"),
            })))
        }
    };
    if instruction.work_order_id.is_some() {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({
            "status": "error",
            "message": format!("work instruction {instruction_id} is already attached to a work order"),
        })));
    }

    let active_model = ActiveModel {
        id: ActiveValue::Set(instruction_id),
        work_order_id: ActiveValue::Set(Some(wo_id)),
        ..Default::default()
    };
    match crate::services::work_instructions_service::update_work_instruction(&db, instruction_id, &active_model).await {
        Ok(Some(item)) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": item,
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": format!("work instruction {instruction_id} not found"),
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to attach work instruction: {e}"),
        }))),
    }
}

/**
Detaches a work instruction from its work order — the "X" control on each
attached row of the WO form. An unknown work order or instruction is a 404;
an instruction not attached to *this* work order is a readable 422.
*/
async fn detach_instruction(
    db: web::Data<DatabaseConnection>,
    path: web::Path<(i32, i32)>,
) -> Result<HttpResponse> {
    let (wo_id, instruction_id) = path.into_inner();

    match crate::services::work_orders_service::get_work_order_by_id(&db, wo_id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Ok(HttpResponse::NotFound().json(json!({
                "status": "error",
                "message": format!("work order {wo_id} not found"),
            })))
        }
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Failed to load work order: {e}"),
            })))
        }
    }

    let instruction = match crate::services::work_instructions_service::get_work_instruction_by_id(&db, instruction_id).await {
        Ok(i) => i,
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Failed to load work instruction: {e}"),
            })))
        }
    };
    let instruction = match instruction {
        Some(i) => i,
        None => {
            return Ok(HttpResponse::NotFound().json(json!({
                "status": "error",
                "message": format!("work instruction {instruction_id} not found"),
            })))
        }
    };
    if instruction.work_order_id != Some(wo_id) {
        return Ok(HttpResponse::UnprocessableEntity().json(json!({
            "status": "error",
            "message": format!("work instruction {instruction_id} is not attached to work order {wo_id}"),
        })));
    }

    let active_model = ActiveModel {
        id: ActiveValue::Set(instruction_id),
        work_order_id: ActiveValue::Set(None),
        ..Default::default()
    };
    match crate::services::work_instructions_service::update_work_instruction(&db, instruction_id, &active_model).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": item,
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": format!("work instruction {instruction_id} not found"),
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to detach work instruction: {e}"),
        }))),
    }
}

/**
Approves (or re-statuses) a work instruction. Approving stamps `approved_at`
server-side — `{"status": "approved"}` alone is the whole approve call. A
status the enum does not know (the legacy `active` included) is a readable
422; an unknown id is a 404.
*/
async fn update_work_instruction(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    let wi_data = body.into_inner();

    let status: ActiveValue<WorkInstructionStatus> =
        match wi_data.get("status").and_then(|v| v.as_str()) {
            Some(s) => match WorkInstructionStatus::from_str(s) {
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
    let mut active_model = ActiveModel {
        id: ActiveValue::Set(id),
        status,
        ..Default::default()
    };
    if matches!(active_model.status, ActiveValue::Set(WorkInstructionStatus::Approved)) {
        active_model.approved_at = ActiveValue::Set(Some(chrono::Utc::now().naive_utc()));
    }

    match crate::services::work_instructions_service::update_work_instruction(&db, id, &active_model).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": item,
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work instruction not found",
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update work instruction: {e}"),
        }))),
    }
}

/**
Lists one instruction's steps in step order — the Work-Instructions page's
left pane. An unknown instruction id returns the empty list; the page
resolves the instruction itself from the catalog.
*/
async fn get_work_instruction_steps(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
) -> Result<HttpResponse> {
    let instruction_id = path.into_inner();
    match crate::services::work_instructions_service::get_work_instruction_steps(&db, instruction_id).await {
        Ok(steps) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": steps,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to load work instruction steps: {e}"),
        }))),
    }
}

/**
Lists work-instruction steps enriched with their work center, instruction and
work order — the routing rows behind step grouping on the instruction page and
the "Routed work" panel on the work centers page (spec
`docs/specs/2026-12-20-work-instruction-step-routing-design.md`).

`?work_center_id=` and `?work_order_id=` are optional and combine; with
neither, every routed and unrouted step is returned. A non-integer filter is a
readable 422.
*/
async fn get_routing_steps(
    db: web::Data<DatabaseConnection>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let mut work_center_id: Option<i32> = None;
    let mut work_order_id: Option<i32> = None;

    for (key, target) in [("work_center_id", &mut work_center_id), ("work_order_id", &mut work_order_id)] {
        if let Some(raw) = query.get(key) {
            match raw.parse::<i32>() {
                Ok(id) => *target = Some(id),
                Err(_) => {
                    return Ok(HttpResponse::UnprocessableEntity().json(json!({
                        "status": "error",
                        "message": format!("{key} must be an integer, got '{raw}'"),
                    })))
                }
            }
        }
    }

    match crate::services::work_instructions_service::get_routing_steps(&db, work_center_id, work_order_id).await {
        Ok(steps) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": steps,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to load routing steps: {e}"),
        }))),
    }
}

/**
Creates one step on an instruction — the authoring form's write path (spec
`docs/specs/2026-12-26-work-instruction-authoring-design.md`). Body:
`description`, `work_center_id` and `deliver_to_location` required; optional
`work_station_id` (a non-cabinet bench in that center), `estimated_time`
(minutes), `tool_ids` (registry instances), `safety_precautions`,
`quality_checkpoints` and `parent_step_id` (a step of the same instruction —
steps nest at most three levels: Step → sub-step → sub-sub-step). An unknown
instruction is a 404; bad references are readable 422s.
*/
async fn create_work_instruction_step(
    db: web::Data<DatabaseConnection>,
    path: web::Path<i32>,
    body: web::Json<serde_json::Value>,
) -> Result<HttpResponse> {
    let instruction_id = path.into_inner();
    let data = body.into_inner();

    match crate::services::work_instructions_service::get_work_instruction_by_id(&db, instruction_id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Ok(HttpResponse::NotFound().json(json!({
                "status": "error",
                "message": format!("work instruction {instruction_id} not found"),
            })))
        }
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Failed to load work instruction: {e}"),
            })))
        }
    }

    let description = match data.get("description").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "description is required",
            })))
        }
    };
    let deliver_to_location = match data.get("deliver_to_location").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "deliver_to_location is required",
            })))
        }
    };

    let work_center_id = match data.get("work_center_id").and_then(|v| v.as_i64()) {
        Some(id) => id as i32,
        None => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "work_center_id is required",
            })))
        }
    };
    match crate::services::work_centers_service::get_work_center_by_id(&db, work_center_id).await {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": format!("work center {work_center_id} not found"),
            })))
        }
        Err(e) => {
            return Ok(HttpResponse::InternalServerError().json(json!({
                "status": "error",
                "message": format!("Failed to load work center: {e}"),
            })))
        }
    }

    let work_station_id = match data.get("work_station_id") {
        None | Some(serde_json::Value::Null) => None,
        Some(v) => match v.as_i64() {
            Some(id) => {
                let id = id as i32;
                match crate::services::work_stations_service::get_work_station_by_id(&db, id).await {
                    Ok(Some(st)) => {
                        if st.is_cabinet {
                            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                                "status": "error",
                                "message": format!("work station {id} is a cabinet — steps pin to benches"),
                            })));
                        }
                        if st.work_center_id != work_center_id {
                            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                                "status": "error",
                                "message": format!("work station {id} is not in work center {work_center_id}"),
                            })));
                        }
                        Some(id)
                    }
                    Ok(None) => {
                        return Ok(HttpResponse::UnprocessableEntity().json(json!({
                            "status": "error",
                            "message": format!("work station {id} not found"),
                        })))
                    }
                    Err(e) => {
                        return Ok(HttpResponse::InternalServerError().json(json!({
                            "status": "error",
                            "message": format!("Failed to load work station: {e}"),
                        })))
                    }
                }
            }
            None => {
                return Ok(HttpResponse::UnprocessableEntity().json(json!({
                    "status": "error",
                    "message": "work_station_id must be an integer",
                })))
            }
        }
    };

    let safety_precautions = data.get("safety_precautions").and_then(|v| v.as_str()).map(str::to_string);
    let quality_checkpoints = data.get("quality_checkpoints").and_then(|v| v.as_str()).map(str::to_string);
    let estimated_time = match data.get("estimated_time") {
        None | Some(serde_json::Value::Null) => None,
        Some(v) => match v.as_f64() {
            Some(t) => Some(t),
            None => {
                return Ok(HttpResponse::UnprocessableEntity().json(json!({
                    "status": "error",
                    "message": "estimated_time must be a number",
                })))
            }
        }
    };

    let mut tool_ids: Vec<i32> = Vec::new();
    match data.get("tool_ids") {
        None | Some(serde_json::Value::Null) => {}
        Some(serde_json::Value::Array(items)) => {
            for item in items {
                match item.as_i64() {
                    Some(id) => {
                        let id = id as i32;
                        if !tool_ids.contains(&id) {
                            tool_ids.push(id);
                        }
                    }
                    None => {
                        return Ok(HttpResponse::UnprocessableEntity().json(json!({
                            "status": "error",
                            "message": "tool_ids must be an array of integers",
                        })))
                    }
                }
            }
        }
        Some(_) => {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": "tool_ids must be an array of integers",
            })))
        }
    }
    if !tool_ids.is_empty() {
        let known: std::collections::HashSet<i32> = match crate::services::tools_service::get_all_tools(&db).await {
            Ok(tools) => tools.into_iter().map(|row| row.tool.id).collect(),
            Err(e) => {
                return Ok(HttpResponse::InternalServerError().json(json!({
                    "status": "error",
                    "message": format!("Failed to load tools: {e}"),
                })))
            }
        };
        let missing: Vec<String> = tool_ids
            .iter()
            .filter(|id| !known.contains(id))
            .map(|id| id.to_string())
            .collect();
        if !missing.is_empty() {
            return Ok(HttpResponse::UnprocessableEntity().json(json!({
                "status": "error",
                "message": format!("unknown tool ids: {}", missing.join(", ")),
            })));
        }
    }

    let parent_step_id = match data.get("parent_step_id") {
        None | Some(serde_json::Value::Null) => None,
        Some(v) => match v.as_i64() {
            Some(id) => {
                let id = id as i32;
                let siblings = match crate::services::work_instructions_service::get_work_instruction_steps(&db, instruction_id).await {
                    Ok(s) => s,
                    Err(e) => {
                        return Ok(HttpResponse::InternalServerError().json(json!({
                            "status": "error",
                            "message": format!("Failed to load instruction steps: {e}"),
                        })))
                    }
                };
                if !siblings.iter().any(|s| s.id == id) {
                    return Ok(HttpResponse::UnprocessableEntity().json(json!({
                        "status": "error",
                        "message": format!("parent step {id} not found on work instruction {instruction_id}"),
                    })));
                }
                // Depth of a step = its position in the parent chain; the
                // bounded walk keeps a corrupt cycle from spinning. The new
                // child would sit one deeper, and steps nest at most three
                // levels (spec decision, 2026-12-26).
                let depth = |step_id: i32| {
                    let mut d = 1;
                    let mut cur = step_id;
                    while d < 16 {
                        match siblings.iter().find(|s| s.id == cur).and_then(|s| s.parent_step_id) {
                            Some(p) => {
                                d += 1;
                                cur = p;
                            }
                            None => break,
                        }
                    }
                    d
                };
                if depth(id) >= 3 {
                    return Ok(HttpResponse::UnprocessableEntity().json(json!({
                        "status": "error",
                        "message": format!("step {id} is already three levels deep — steps nest at most Step → sub-step → sub-sub-step"),
                    })));
                }
                Some(id)
            }
            None => {
                return Ok(HttpResponse::UnprocessableEntity().json(json!({
                    "status": "error",
                    "message": "parent_step_id must be an integer",
                })))
            }
        }
    };

    match crate::services::work_instructions_service::create_step(
        &db,
        instruction_id,
        parent_step_id,
        &description,
        work_center_id,
        work_station_id,
        estimated_time,
        safety_precautions.as_deref(),
        quality_checkpoints.as_deref(),
        &deliver_to_location,
        &tool_ids,
    )
    .await
    {
        Ok(step) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": step,
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create step: {e}"),
        }))),
    }
}