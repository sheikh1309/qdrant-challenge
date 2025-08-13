use crate::core::error::ProxyResult;
use crate::infrastructure::client::InferenceClient;
use std::sync::Arc;

pub struct HealthChecker {
    inference_client: Arc<InferenceClient>,
}

impl HealthChecker {
    pub fn new(inference_client: Arc<InferenceClient>) -> Self {
        Self { inference_client }
    }

    pub async fn check_inference_service(&self) -> ProxyResult<()> {
        self.inference_client
            .embed_batch(vec!["health check".to_string()])
            .await
            .map(|_| ())
    }
}