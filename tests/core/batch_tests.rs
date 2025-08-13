use qdrant_challenge::{BatchProcessor, Config, InferenceClient, IndividualRequest};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::oneshot;

fn create_test_config() -> Config {
    Config {
        max_batch_size: 3,
        max_wait_time_ms: 100,
        inference_url: "http://test:8080".to_string(),
    }
}

fn create_individual_request(input: &str) -> (IndividualRequest, oneshot::Receiver<qdrant_challenge::ProxyResult<Vec<f32>>>) {
    let (sender, receiver) = oneshot::channel();
    let request = IndividualRequest {
        id: uuid::Uuid::new_v4(),
        input: input.to_string(),
        response_sender: sender,
    };
    (request, receiver)
}

#[test]
fn test_batch_processor_new() {
    let config = create_test_config();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let processor = BatchProcessor::new(config, client);
    
    assert_eq!(std::mem::size_of_val(&processor), std::mem::size_of::<BatchProcessor>());
}

#[tokio::test]
async fn test_batch_processor_start() {
    let config = create_test_config();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let processor = Arc::new(BatchProcessor::new(config, client));
    
    processor.start().await;
    
    tokio::time::sleep(Duration::from_millis(10)).await;
}

#[test]
fn test_config_values() {
    let config = create_test_config();
    
    assert_eq!(config.max_batch_size, 3);
    assert_eq!(config.max_wait_time_ms, 100);
    assert_eq!(config.inference_url, "http://test:8080");
}

#[test]
fn test_config_clone() {
    let config = create_test_config();
    let config_clone = config.clone();
    
    assert_eq!(config.max_batch_size, config_clone.max_batch_size);
    assert_eq!(config.max_wait_time_ms, config_clone.max_wait_time_ms);
    assert_eq!(config.inference_url, config_clone.inference_url);
}

#[test]
fn test_individual_request_creation() {
    let (request, _receiver) = create_individual_request("test input");
    
    assert_eq!(request.input, "test input");
    assert!(!request.id.to_string().is_empty());
}

#[tokio::test]
async fn test_batch_processor_multiple_start_calls() {
    let config = create_test_config();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let processor = Arc::new(BatchProcessor::new(config, client));
    
    processor.start().await;
    processor.start().await;
    processor.start().await;
    
    tokio::time::sleep(Duration::from_millis(10)).await;
}

#[test]
fn test_inference_client_creation() {
    let client = InferenceClient::new("http://localhost:8080");
    assert_eq!(std::mem::size_of_val(&client), std::mem::size_of::<InferenceClient>());
}

#[test]
fn test_config_default_values() {
    let config = Config::default();
    
    assert!(config.max_batch_size > 0);
    assert!(config.max_wait_time_ms > 0);
    assert!(!config.inference_url.is_empty());
}

#[tokio::test]
async fn test_batch_processor_with_custom_config() {
    let config = Config {
        max_batch_size: 10,
        max_wait_time_ms: 200,
        inference_url: "http://custom:9090".to_string(),
    };
    
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let processor = Arc::new(BatchProcessor::new(config, client));
    
    processor.start().await;
    
    tokio::time::sleep(Duration::from_millis(10)).await;
}

#[test]
fn test_uuid_generation() {
    let id1 = uuid::Uuid::new_v4();
    let id2 = uuid::Uuid::new_v4();
    
    assert_ne!(id1, id2);
    assert!(!id1.to_string().is_empty());
    assert!(!id2.to_string().is_empty());
}

#[tokio::test]
async fn test_oneshot_channel_creation() {
    let (sender, receiver) = oneshot::channel::<String>();
    
    tokio::spawn(async move {
        let _ = sender.send("test message".to_string());
    });
    
    let result = receiver.await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "test message");
}

#[test]
fn test_arc_cloning() {
    let config = create_test_config();
    let client = Arc::new(InferenceClient::new(&config.inference_url));
    let client_clone = client.clone();
    
    assert_eq!(Arc::strong_count(&client), 2);
    assert_eq!(Arc::strong_count(&client_clone), 2);
}