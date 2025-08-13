use crate::core::config::types::Config;
use anyhow::Result;

impl Config {
    pub fn validate(&self) -> Result<()> {
        if self.max_batch_size == 0 {
            return Err(anyhow::anyhow!("max_batch_size must be greater than 0"));
        }
        
        if self.max_wait_time_ms == 0 {
            return Err(anyhow::anyhow!("max_wait_time_ms must be greater than 0"));
        }
        
        if self.inference_url.is_empty() {
            return Err(anyhow::anyhow!("inference_url cannot be empty"));
        }
        
        Ok(())
    }
}