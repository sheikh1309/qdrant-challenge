use crate::core::error::{ProxyError, ProxyResult};
use crate::infrastructure::client::http::create_http_client;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, error, info};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbedRequest {
    pub inputs: Vec<String>,
}

#[derive(Debug)]
pub struct IndividualRequest {
    pub id: uuid::Uuid,
    pub input: String,
    pub response_sender: tokio::sync::oneshot::Sender<ProxyResult<Vec<f32>>>,
}

#[derive(Debug)]
pub struct InferenceClient {
    client: Client,
    base_url: String,
}

impl InferenceClient {
    pub fn new(base_url: &str) -> Self {
        let client = create_http_client(Duration::from_secs(30))
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: base_url.to_string(),
        }
    }

    pub async fn embed_batch(&self, inputs: Vec<String>) -> ProxyResult<Vec<Vec<f32>>> {
        if inputs.is_empty() {
            return Ok(vec![]);
        }

        let request = EmbedRequest { inputs: inputs.clone() };
        let url = format!("{}/embed", self.base_url);

        debug!("Sending batch request with {} inputs to {}", inputs.len(), url);

        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                error!("Failed to send request to inference service: {}", e);
                ProxyError::InferenceError(e.to_string())
            })?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            error!("Inference service returned error {}: {}", status, text);
            return Err(ProxyError::ServiceUnavailable {
                message: format!("Inference service returned status {}: {}", status, text),
            });
        }

        let embeddings: Vec<Vec<f32>> = response.json().await.map_err(|e| {
            error!("Failed to parse response from inference service: {}", e);
            ProxyError::SerializationError(e.to_string())
        })?;

        info!("Successfully processed batch of {} embeddings", embeddings.len());

        Ok(embeddings)
    }
}