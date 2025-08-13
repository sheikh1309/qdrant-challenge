use qdrant_challenge::ProxyError;
use axum::{http::StatusCode, response::IntoResponse};

#[test]
fn test_proxy_error_clone() {
    let error = ProxyError::InvalidRequest {
        message: "Test error".to_string(),
    };
    let cloned_error = error.clone();
    
    match (error, cloned_error) {
        (ProxyError::InvalidRequest { message: msg1 }, ProxyError::InvalidRequest { message: msg2 }) => {
            assert_eq!(msg1, msg2);
        }
        _ => panic!("Error types don't match"),
    }
}

#[test]
fn test_proxy_error_display() {
    let error = ProxyError::TimeoutError { timeout_ms: 5000 };
    let error_string = error.to_string();
    assert!(error_string.contains("5000ms"));
}

#[test]
fn test_proxy_error_into_response() {
    let error = ProxyError::InvalidRequest {
        message: "Test error".to_string(),
    };
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[test]
fn test_inference_error_into_response() {
    let error = ProxyError::InferenceError("Connection failed".to_string());
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
}

#[test]
fn test_timeout_error_into_response() {
    let error = ProxyError::TimeoutError { timeout_ms: 1000 };
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::REQUEST_TIMEOUT);
}

#[test]
fn test_service_unavailable_error_into_response() {
    let error = ProxyError::ServiceUnavailable {
        message: "Service down".to_string(),
    };
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}