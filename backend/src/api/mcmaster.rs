//! McMaster-Carr product lookup for the Add-Asset wizard's Buy flow
//! (docs/mcmaster-api-research-brief.md).
//!
//! Both routes are proxies: the browser never talks to api.mcmaster.com
//! (it requires mTLS + Bearer auth held server-side). NOTE: like every
//! other route in this API these are unauthenticated until the planned
//! internal auth/RBAC feature lands.

use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse, Result};
use serde::Deserialize;
use serde_json::json;

use crate::services::mcmaster_service::{shared_client, McMasterError};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/vendors/mcmaster/product", web::get().to(get_mcmaster_product))
        .route("/api/vendors/mcmaster/image", web::get().to(get_mcmaster_image));
}

#[derive(Deserialize)]
struct UrlQuery {
    url: String,
}

#[derive(Deserialize)]
struct PathQuery {
    path: String,
}

fn error_response(status: StatusCode, message: String) -> HttpResponse {
    HttpResponse::build(status).json(json!({ "status": "error", "message": message }))
}

/// Map service errors onto clean HTTP responses the wizard can display.
fn map_error(e: &McMasterError) -> (StatusCode, String) {
    match e {
        McMasterError::NotConfigured => (StatusCode::SERVICE_UNAVAILABLE, e.to_string()),
        McMasterError::Config(m) => (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("McMaster-Carr API access is not configured on this server ({m})"),
        ),
        McMasterError::InvalidUrl(_) | McMasterError::InvalidPartNumber(_) => {
            (StatusCode::BAD_REQUEST, e.to_string())
        }
        McMasterError::ProductNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
        McMasterError::AuthFailed(m) => (
            StatusCode::BAD_GATEWAY,
            format!("McMaster-Carr rejected the configured credentials: {m}"),
        ),
        other => (StatusCode::BAD_GATEWAY, other.to_string()),
    }
}

/// GET /api/vendors/mcmaster/product?url=<pasted product URL or part number>
///
/// Returns the normalized product record the wizard pre-fills from:
/// `{ status: "success", data: { partNumber, name, unitCost, dimensions,
/// weight, uomCode, imagePath, cadLinks, … } }`.
async fn get_mcmaster_product(query: web::Query<UrlQuery>) -> Result<HttpResponse> {
    let client = match shared_client() {
        Ok(c) => c,
        Err(msg) => {
            return Ok(error_response(StatusCode::SERVICE_UNAVAILABLE, msg.to_string()));
        }
    };
    match client.fetch_product(&query.url).await {
        Ok(info) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": info }))),
        Err(e) => {
            let (status, message) = map_error(&e);
            Ok(error_response(status, message))
        }
    }
}

/// GET /api/vendors/mcmaster/image?path=<relative /v1/images/… path from
/// Links[]> — streams the product image through the backend (the McMaster
/// API is mTLS-gated, so an <img> tag cannot hit it directly).
async fn get_mcmaster_image(query: web::Query<PathQuery>) -> Result<HttpResponse> {
    let client = match shared_client() {
        Ok(c) => c,
        Err(msg) => {
            return Ok(error_response(StatusCode::SERVICE_UNAVAILABLE, msg.to_string()));
        }
    };
    match client.fetch_image(&query.path).await {
        Ok((content_type, bytes)) => Ok(HttpResponse::Ok()
            .content_type(content_type)
            .insert_header((actix_web::http::header::CACHE_CONTROL, "private, max-age=3600"))
            .body(bytes)),
        Err(e) => {
            let (status, message) = map_error(&e);
            Ok(error_response(status, message))
        }
    }
}
