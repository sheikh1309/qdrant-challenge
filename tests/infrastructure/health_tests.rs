use qdrant_challenge::{InferenceClient, ProxyError};
use qdrant_challenge::infrastructure::health::{checker::HealthChecker, metrics::ServiceMetrics};
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tokio::task;
use wiremock::{
    matchers::{method, path},
    Mock, MockServer, ResponseTemplate,
};

async fn create_mock_server() -> MockServer {
    MockServer::start().await
}

#[tokio::test]
async fn test_health_checker_new() {
    let client = Arc::new(InferenceClient::new("http://localhost:8080"));
    let health_checker = HealthChecker::new(client);
    
    assert_eq!(std::mem::size_of_val(&health_checker), std::mem::size_of::<HealthChecker>());
}

#[tokio::test]
async fn test_health_checker_success() {
    let mock_server = create_mock_server().await;
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            [0.1, 0.2, 0.3]
        ])))
        .mount(&mock_server)
        .await;
    
    let client = Arc::new(InferenceClient::new(&mock_server.uri()));
    let health_checker = HealthChecker::new(client);
    
    let result = health_checker.check_inference_service().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_health_checker_failure() {
    let mock_server = create_mock_server().await;
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(ResponseTemplate::new(500).set_body_string("Service unavailable"))
        .mount(&mock_server)
        .await;
    
    let client = Arc::new(InferenceClient::new(&mock_server.uri()));
    let health_checker = HealthChecker::new(client);
    
    let result = health_checker.check_inference_service().await;
    assert!(result.is_err());
    match result.unwrap_err() {
        ProxyError::ServiceUnavailable { .. } => {},
        _ => panic!("Expected ServiceUnavailable error"),
    }
}

#[tokio::test]
async fn test_health_checker_connection_failure() {
    let client = Arc::new(InferenceClient::new("http://localhost:99999"));
    let health_checker = HealthChecker::new(client);
    
    let result = health_checker.check_inference_service().await;
    assert!(result.is_err());
    match result.unwrap_err() {
        ProxyError::InferenceError(_) => {},
        _ => panic!("Expected InferenceError"),
    }
}

#[tokio::test]
async fn test_service_metrics_new() {
    let metrics = ServiceMetrics::new();
    let (total, successful, failed) = metrics.get_stats();
    
    assert_eq!(total, 0);
    assert_eq!(successful, 0);
    assert_eq!(failed, 0);
}

#[tokio::test]
async fn test_service_metrics_increment_total() {
    let metrics = ServiceMetrics::new();
    
    metrics.increment_total();
    metrics.increment_total();
    metrics.increment_total();
    
    let (total, successful, failed) = metrics.get_stats();
    assert_eq!(total, 3);
    assert_eq!(successful, 0);
    assert_eq!(failed, 0);
}

#[tokio::test]
async fn test_service_metrics_increment_successful() {
    let metrics = ServiceMetrics::new();
    
    metrics.increment_successful();
    metrics.increment_successful();
    
    let (total, successful, failed) = metrics.get_stats();
    assert_eq!(total, 0);
    assert_eq!(successful, 2);
    assert_eq!(failed, 0);
}

#[tokio::test]
async fn test_service_metrics_increment_failed() {
    let metrics = ServiceMetrics::new();
    
    metrics.increment_failed();
    
    let (total, successful, failed) = metrics.get_stats();
    assert_eq!(total, 0);
    assert_eq!(successful, 0);
    assert_eq!(failed, 1);
}

#[tokio::test]
async fn test_service_metrics_mixed_operations() {
    let metrics = ServiceMetrics::new();
    
    metrics.increment_total();
    metrics.increment_successful();
    metrics.increment_total();
    metrics.increment_failed();
    metrics.increment_total();
    metrics.increment_successful();
    
    let (total, successful, failed) = metrics.get_stats();
    assert_eq!(total, 3);
    assert_eq!(successful, 2);
    assert_eq!(failed, 1);
}

#[tokio::test]
async fn test_service_metrics_concurrent_access() {
    let metrics = Arc::new(ServiceMetrics::new());
    let mut handles = vec![];
    
    for i in 0..100 {
        let metrics_clone = metrics.clone();
        let handle = task::spawn(async move {
            if i % 3 == 0 {
                metrics_clone.increment_total();
            } else if i % 3 == 1 {
                metrics_clone.increment_successful();
            } else {
                metrics_clone.increment_failed();
            }
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.await.unwrap();
    }
    
    let (total, successful, failed) = metrics.get_stats();
    assert_eq!(total + successful + failed, 100);
    assert!(total > 0);
    assert!(successful > 0);
    assert!(failed > 0);
}

#[tokio::test]
async fn test_service_metrics_atomic_consistency() {
    let metrics = ServiceMetrics::new();
    
    for _ in 0..1000 {
        metrics.increment_total();
    }
    
    assert_eq!(metrics.total_requests.load(Ordering::Relaxed), 1000);
    assert_eq!(metrics.successful_requests.load(Ordering::Relaxed), 0);
    assert_eq!(metrics.failed_requests.load(Ordering::Relaxed), 0);
}

#[tokio::test] 
async fn test_service_metrics_thread_safety() {
    let metrics = Arc::new(ServiceMetrics::new());
    let num_threads = 10;
    let increments_per_thread = 100;
    
    let mut handles = vec![];
    
    for _ in 0..num_threads {
        let metrics_clone = metrics.clone();
        let handle = task::spawn(async move {
            for _ in 0..increments_per_thread {
                metrics_clone.increment_total();
                metrics_clone.increment_successful();
                metrics_clone.increment_failed();
            }
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.await.unwrap();
    }
    
    let expected_count = num_threads * increments_per_thread;
    let (total, successful, failed) = metrics.get_stats();
    
    assert_eq!(total, expected_count);
    assert_eq!(successful, expected_count);
    assert_eq!(failed, expected_count);
}