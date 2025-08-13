use anyhow::Result;
use std::sync::Arc;
use tracing::{info, Level};
use tracing_subscriber;

use qdrant_challenge::{
    BatchProcessor, Config, InferenceClient,
};
use qdrant_challenge::api::server::Server;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    let config_file = std::env::var("CONFIG_FILE").unwrap_or_else(|_| "config.json".to_string());
    
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .unwrap_or(3000);
    
    let inference_url = std::env::var("INFERENCE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    
    let max_batch_size = std::env::var("MAX_BATCH_SIZE")
        .unwrap_or_else(|_| "32".to_string())
        .parse::<usize>()
        .unwrap_or(32);
    
    let max_wait_time_ms = std::env::var("MAX_WAIT_TIME_MS")
        .unwrap_or_else(|_| "100".to_string())
        .parse::<u64>()
        .unwrap_or(100);

    info!("Starting auto-batching proxy server");
    info!("Port: {}", port);
    info!("Inference URL: {}", inference_url);
    info!("Max batch size: {}", max_batch_size);
    info!("Max wait time: {}ms", max_wait_time_ms);

    let mut config = if std::path::Path::new(&config_file).exists() {
        match Config::from_file(&config_file) {
            Ok(config) => {
                info!("Loaded configuration from {}", config_file);
                config
            }
            Err(e) => {
                info!("Failed to load config file {}: {}. Using environment variables.", config_file, e);
                Config {
                    max_batch_size,
                    max_wait_time_ms,
                    inference_url: inference_url.clone(),
                }
            }
        }
    } else {
        Config {
            max_batch_size,
            max_wait_time_ms,
            inference_url: inference_url.clone(),
        }
    };

    if max_batch_size != 32 {
        config.max_batch_size = max_batch_size;
    }

    if max_wait_time_ms != 100 {
        config.max_wait_time_ms = max_wait_time_ms;
    }

    if inference_url != "http://127.0.0.1:8080" {
        config.inference_url = inference_url.clone();
    }

    if let Err(e) = config.validate() {
        return Err(anyhow::anyhow!("Invalid configuration: {}", e));
    }

    let client = Arc::new(InferenceClient::new(&config.inference_url));

    let batch_processor = Arc::new(BatchProcessor::new(config.clone(), client.clone()));

    batch_processor.start().await;
    
    let server = Server::new(config, batch_processor);
    let addr = format!("0.0.0.0:{}", port).parse()?;
    
    server.serve(addr).await?;

    Ok(())
}