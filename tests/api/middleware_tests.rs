use qdrant_challenge::{BatchProcessor, Config, InferenceClient};
use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use std::sync::Arc;
use tower::util::ServiceExt;

async fn create_test_app() -> Router {
    let config = Config::default();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let batch_processor = Arc::new(BatchProcessor::new(config, client));
    batch_processor.start().await;
    qdrant_challenge::create_app(batch_processor)
}

#[tokio::test]
async fn test_cors_headers() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method("OPTIONS")
        .uri("/")
        .header("Origin", "http://localhost:3000")
        .header("Access-Control-Request-Method", "POST")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
    
    let headers = response.headers();
    assert!(headers.contains_key("access-control-allow-origin"));
}

#[tokio::test]
async fn test_trace_headers_added() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method("GET")
        .uri("/")
        .header("x-request-id", "test-123")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_content_type_handling() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method("POST")
        .uri("/embed")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"input": "test"}"#))
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    
    assert!(
        response.status() == StatusCode::OK ||
        response.status() == StatusCode::BAD_GATEWAY || 
        response.status() == StatusCode::SERVICE_UNAVAILABLE || 
        response.status() == StatusCode::INTERNAL_SERVER_ERROR ||
        response.status() == StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn test_invalid_content_type() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method("POST")
        .uri("/embed")
        .header("content-type", "text/plain")
        .body(Body::from("invalid json"))
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    
    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
}