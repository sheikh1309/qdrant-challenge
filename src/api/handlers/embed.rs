use crate::core::batch::BatchProcessor;
use crate::core::config::Config;
use crate::core::error::{ProxyError, ProxyResult};
use axum::{
    extract::State,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::info;

#[derive(Debug, Deserialize)]
pub struct EmbedRequest {
    pub input: String,
}

#[derive(Debug, Serialize)]
pub struct EmbedResponse {
    pub embedding: Vec<f32>,
}

#[derive(Debug, Deserialize)]
pub struct BatchEmbedRequest {
    pub inputs: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct BatchEmbedResponse {
    pub embeddings: Vec<Vec<f32>>,
}

#[derive(Debug)]
pub struct AppState {
    pub batch_processor: Arc<BatchProcessor>,
    pub start_time: std::time::Instant,
    pub config: Config,
}
pub async fn embed_single_handler(
    State(state): State<Arc<AppState>>,
    Json(request): Json<EmbedRequest>,
) -> ProxyResult<Json<EmbedResponse>> {
    info!("Received single embed request");

    if request.input.trim().is_empty() {
        return Err(ProxyError::InvalidRequest {
            message: "Input cannot be empty".to_string(),
        });
    }

    let embedding = state.batch_processor.submit_request(request.input).await?;

    Ok(Json(EmbedResponse { embedding }))
}


pub async fn embed_batch_handler(
    State(state): State<Arc<AppState>>,
    Json(request): Json<BatchEmbedRequest>,
) -> ProxyResult<Json<BatchEmbedResponse>> {
    info!("Received batch embed request with {} inputs", request.inputs.len());

    if request.inputs.is_empty() {
        return Err(ProxyError::InvalidRequest {
            message: "Inputs cannot be empty".to_string(),
        });
    }

    for input in &request.inputs {
        if input.trim().is_empty() {
            return Err(ProxyError::InvalidRequest {
                message: "Individual inputs cannot be empty".to_string(),
            });
        }
    }

    let embeddings = state.batch_processor.process_batch_direct(request.inputs).await?;

    Ok(Json(BatchEmbedResponse { embeddings }))
}