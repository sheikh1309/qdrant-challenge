use crate::api::handlers::embed::AppState;
use crate::utils::time::format_duration;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Serialize;
use std::sync::Arc;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub message: String,
    pub uptime: String,
    pub inference_service: String,
    pub version: String,
}
pub async fn health_handler(State(state): State<Arc<AppState>>) -> Response {
    let uptime = format_duration(state.start_time.elapsed());
    
    match state.batch_processor.submit_request("health".to_string()).await {
        Ok(_) => {
            let response = HealthResponse {
                status: "healthy".to_string(),
                message: "All services operational".to_string(),
                uptime,
                inference_service: "healthy".to_string(),
                version: "0.1.0".to_string(),
            };
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(_) => {
            let response = HealthResponse {
                status: "degraded".to_string(),
                message: "Proxy running but inference service unavailable".to_string(),
                uptime,
                inference_service: "unhealthy".to_string(),
                version: "0.1.0".to_string(),
            };
            (StatusCode::SERVICE_UNAVAILABLE, Json(response)).into_response()
        }
    }
}