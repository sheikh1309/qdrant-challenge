use crate::core::error::types::ProxyError;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

impl IntoResponse for ProxyError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ProxyError::InferenceError(_) => (
                StatusCode::BAD_GATEWAY,
                "Inference service is unavailable",
            ),
            ProxyError::SerializationError(_) => (
                StatusCode::BAD_REQUEST,
                "Invalid request format",
            ),
            ProxyError::TimeoutError { .. } => (
                StatusCode::REQUEST_TIMEOUT,
                "Request timed out",
            ),
            ProxyError::BatchError { .. } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Batch processing failed",
            ),
            ProxyError::InvalidRequest { .. } => (
                StatusCode::BAD_REQUEST,
                "Invalid request",
            ),
            ProxyError::ServiceUnavailable { .. } => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Service temporarily unavailable",
            ),
        };

        let body = Json(json!({
            "error": error_message,
            "details": self.to_string(),
        }));

        (status, body).into_response()
    }
}