use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub max_batch_size: usize,
    pub max_wait_time_ms: u64,
    pub inference_url: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_batch_size: 32,
            max_wait_time_ms: 100,
            inference_url: "http://inference:80".to_string(),
        }
    }
}