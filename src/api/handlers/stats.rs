use crate::api::handlers::embed::AppState;
use axum::{
    extract::State,
    response::Json,
};
use serde::Serialize;
use std::sync::Arc;

#[derive(Debug, Serialize)]
pub struct StatsResponse {
    pub service: String,
    pub version: String,
    pub uptime: String,
}
pub async fn stats_handler(State(state): State<Arc<AppState>>) -> Json<StatsResponse> {
    let uptime = state.start_time.elapsed();
    let uptime_str = format!(
        "{}d {}h {}m {}s",
        uptime.as_secs() / 86400,
        (uptime.as_secs() % 86400) / 3600,
        (uptime.as_secs() % 3600) / 60,
        uptime.as_secs() % 60
    );

    Json(StatsResponse {
        service: "qdrant-challenge".to_string(),
        version: "0.1.0".to_string(),
        uptime: uptime_str,
    })
}