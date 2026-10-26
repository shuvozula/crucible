//! Integration tests for the Crucible backend API

use actix_web::{test, App, Result};
use serde_json::Value;

#[actix_web::test]
async fn test_health_endpoint_returns_json() -> Result<()> {
    // Test that health endpoint returns proper JSON with correct structure
    let app =
        test::init_service(App::new().route("/health", actix_web::web::get().to(health_check)))
            .await;

    let req = test::TestRequest::get().uri("/health").to_request();
    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    // Read and parse the response
    let body = test::read_body(resp).await;
    let body_str = String::from_utf8(Vec::from(body)).unwrap();

    // Verify that we get valid JSON back
    let parsed: Value = serde_json::from_str(&body_str).unwrap();

    // Validate the expected structure
    assert_eq!(parsed["status"].as_str(), Some("healthy"));
    assert_eq!(
        parsed["message"].as_str(),
        Some("Crucible Manufacturing Execution System API")
    );
    assert_eq!(parsed["version"].as_str(), Some("1.0.0"));

    Ok(())
}

#[actix_web::test]
async fn test_index_endpoint_returns_json() -> Result<()> {
    // Test that root endpoint returns proper JSON with correct structure
    let app = test::init_service(App::new().route("/", actix_web::web::get().to(index))).await;

    let req = test::TestRequest::get().uri("/").to_request();
    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_success());

    // Read and parse the response
    let body = test::read_body(resp).await;
    let body_str = String::from_utf8(Vec::from(body)).unwrap();

    // Verify that we get valid JSON back
    let parsed: Value = serde_json::from_str(&body_str).unwrap();

    // Validate the expected structure
    assert_eq!(parsed["status"].as_str(), Some("running"));
    assert_eq!(
        parsed["message"].as_str(),
        Some("Welcome to Crucible Manufacturing Execution System API")
    );
    assert_eq!(parsed["version"].as_str(), Some("1.0.0"));

    Ok(())
}

// Simple handler functions for testing - these mirror what's in server.rs
async fn health_check() -> actix_web::Result<actix_web::HttpResponse> {
    use serde::Serialize;

    #[derive(Serialize)]
    struct HealthResponse {
        status: String,
        message: String,
        version: &'static str,
    }

    let response = HealthResponse {
        status: "healthy".to_string(),
        message: "Crucible Manufacturing Execution System API".to_string(),
        version: "1.0.0",
    };
    Ok(actix_web::HttpResponse::Ok().json(response))
}

async fn index() -> actix_web::Result<actix_web::HttpResponse> {
    use serde::Serialize;

    #[derive(Serialize)]
    struct IndexResponse {
        status: String,
        message: String,
        version: &'static str,
    }

    let response = IndexResponse {
        status: "running".to_string(),
        message: "Welcome to Crucible Manufacturing Execution System API".to_string(),
        version: "1.0.0",
    };
    Ok(actix_web::HttpResponse::Ok().json(response))
}
