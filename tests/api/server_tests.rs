use qdrant_challenge::{BatchProcessor, Config, InferenceClient, create_app};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use std::sync::Arc;
use tower::util::ServiceExt;

#[tokio::test]
async fn test_server_creation() {
    let config = Config::default();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let batch_processor = Arc::new(BatchProcessor::new(config, client));
    batch_processor.start().await;
    
    let app = create_app(batch_processor);
    
    assert_eq!(std::mem::size_of_val(&app), std::mem::size_of::<axum::Router>());
}

#[tokio::test]
async fn test_all_routes_exist() {
    let config = Config::default();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let batch_processor = Arc::new(BatchProcessor::new(config, client));
    batch_processor.start().await;
    
    let app = create_app(batch_processor);
    
    let routes = vec![
        ("/", "GET"),
        ("/health", "GET"),
        ("/stats", "GET"),
        ("/embed", "POST"),
        ("/embed/batch", "POST"),
    ];
    
    for (path, method) in routes {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .body(Body::empty())
            .unwrap();
        
        let response = app.clone().oneshot(request).await.unwrap();
        
        assert_ne!(response.status(), StatusCode::NOT_FOUND, "Route {} {} not found", method, path);
    }
}

#[tokio::test]
async fn test_server_handles_concurrent_requests() {
    let config = Config::default();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let batch_processor = Arc::new(BatchProcessor::new(config, client));
    batch_processor.start().await;
    
    let app = create_app(batch_processor);
    
    let mut handles = vec![];
    
    for i in 0..10 {
        let app_clone = app.clone();
        let handle = tokio::spawn(async move {
            let request = Request::builder()
                .method("GET")
                .uri("/")
                .body(Body::empty())
                .unwrap();
            
            let response = app_clone.oneshot(request).await.unwrap();
            (i, response.status())
        });
        handles.push(handle);
    }
    
    for handle in handles {
        let (i, status) = handle.await.unwrap();
        assert_eq!(status, StatusCode::OK, "Request {} failed", i);
    }
}

#[tokio::test]
async fn test_server_state_sharing() {
    let config = Config::default();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let batch_processor = Arc::new(BatchProcessor::new(config, client));
    batch_processor.start().await;
    
    let app = create_app(batch_processor);
    
    let request1 = Request::builder()
        .method("GET")
        .uri("/stats")
        .body(Body::empty())
        .unwrap();
    
    let response1 = app.clone().oneshot(request1).await.unwrap();
    assert_eq!(response1.status(), StatusCode::OK);
    
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    
    let request2 = Request::builder()
        .method("GET")
        .uri("/stats")
        .body(Body::empty())
        .unwrap();
    
    let response2 = app.oneshot(request2).await.unwrap();
    assert_eq!(response2.status(), StatusCode::OK);
}