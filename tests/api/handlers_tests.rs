use qdrant_challenge::{BatchProcessor, Config, InferenceClient};
use axum::{
    body::Body,
    http::{Request, StatusCode},
    response::Response,
    Router,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::util::ServiceExt;

async fn create_test_app() -> Router {
    let config = Config {
        max_batch_size: 2,
        max_wait_time_ms: 50,
        inference_url: "http://test:8080".to_string(),
    };
    
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let batch_processor = Arc::new(BatchProcessor::new(config, client));
    batch_processor.start().await;
    
    qdrant_challenge::create_app(batch_processor)
}

async fn send_request(app: &Router, method: &str, uri: &str, body: Value) -> Response<Body> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    
    app.clone().oneshot(request).await.unwrap()
}

#[tokio::test]
async fn test_root_endpoint() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "GET", "/", json!({})).await;
    
    assert_eq!(response.status(), StatusCode::OK);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    
    assert_eq!(json["service"], "qdrant-challenge");
    assert_eq!(json["version"], "0.1.0");
    assert!(json["endpoints"].is_object());
}

#[tokio::test]
async fn test_health_endpoint() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "GET", "/health", json!({})).await;
    
    assert!(response.status() == StatusCode::OK || response.status() == StatusCode::SERVICE_UNAVAILABLE);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    
    assert!(json["status"].is_string());
    assert!(json["message"].is_string());
}

#[tokio::test]
async fn test_stats_endpoint() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "GET", "/stats", json!({})).await;
    
    assert_eq!(response.status(), StatusCode::OK);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    
    assert_eq!(json["service"], "qdrant-challenge");
    assert_eq!(json["version"], "0.1.0");
    assert!(json["uptime"].is_string());
}

#[tokio::test]
async fn test_embed_endpoint_invalid_empty_input() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "POST", "/embed", json!({"input": ""})).await;
    
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    
    assert_eq!(json["error"], "Invalid request");
    assert!(json["details"].as_str().unwrap().contains("empty"));
}

#[tokio::test]
async fn test_embed_endpoint_invalid_format() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "POST", "/embed", json!({"invalid": "field"})).await;
    
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();
    
    // For 422 status, the response might not be JSON
    if !body_str.is_empty() && body_str.starts_with('{') {
        let json: Value = serde_json::from_slice(&body).unwrap();
        assert!(json.is_object());
    } else {
        // Just verify that we got a response
        assert!(!body_str.is_empty());
    }
}

#[tokio::test]
async fn test_embed_batch_endpoint_empty_inputs() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "POST", "/embed/batch", json!({"inputs": []})).await;
    
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&body).unwrap();
    
    assert_eq!(json["error"], "Invalid request");
    assert!(json["details"].as_str().unwrap().contains("cannot be empty"));
}

#[tokio::test]
async fn test_embed_batch_endpoint_empty_individual_input() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "POST", "/embed/batch", json!({"inputs": ["valid", ""]})).await;
    
    assert!(response.status() == StatusCode::BAD_REQUEST || response.status() == StatusCode::BAD_GATEWAY);
    
    if response.status() == StatusCode::BAD_REQUEST {
        let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json: Value = serde_json::from_slice(&body).unwrap();
        
        assert_eq!(json["error"], "Invalid request");
        assert!(json["details"].as_str().unwrap().contains("Individual inputs cannot be empty"));
    }
}

#[tokio::test]
async fn test_invalid_endpoint() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "GET", "/nonexistent", json!({})).await;
    
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_method_not_allowed() {
    let app = create_test_app().await;
    
    let response = send_request(&app, "DELETE", "/embed", json!({})).await;
    
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}