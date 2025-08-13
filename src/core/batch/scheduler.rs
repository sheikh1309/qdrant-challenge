use crate::core::batch::queue::BatchQueue;
use crate::core::config::Config;
use std::time::Duration;

pub struct BatchScheduler;

impl BatchScheduler {
    pub fn should_process_batch(queue: &BatchQueue, config: &Config) -> bool {
        if queue.len() >= config.max_batch_size {
            return true;
        }

        if let Some(age) = queue.oldest_request_age() {
            if age >= Duration::from_millis(config.max_wait_time_ms) {
                return true;
            }
        }

        false
    }

    pub fn processing_interval() -> Duration {
        Duration::from_millis(10)
    }
}