use qdrant_challenge::{InferenceClient, ProxyError};
use serde_json::json;
use tokio::time::Duration;
use wiremock::{
    matchers::{method, path},
    Mock, MockServer, ResponseTemplate,
};

async fn create_mock_server() -> MockServer {
    MockServer::start().await
}

#[tokio::test]
async fn test_inference_client_new() {
    let client = InferenceClient::new("http://localhost:8080");
    assert_eq!(std::mem::size_of_val(&client), std::mem::size_of::<InferenceClient>());
}

#[tokio::test]
async fn test_embed_batch_empty_input() {
    let client = InferenceClient::new("http://localhost:8080");
    let result = client.embed_batch(vec![]).await;
    
    assert!(result.is_ok());
    let embeddings = result.unwrap();
    assert!(embeddings.is_empty());
}

#[tokio::test]
async fn test_embed_batch_success() {
    let mock_server = create_mock_server().await;
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            [0.1, 0.2, 0.3],
            [0.4, 0.5, 0.6]
        ])))
        .mount(&mock_server)
        .await;
    
    let client = InferenceClient::new(&mock_server.uri());
    let inputs = vec!["test input 1".to_string(), "test input 2".to_string()];
    let result = client.embed_batch(inputs).await;
    
    assert!(result.is_ok());
    let embeddings = result.unwrap();
    assert_eq!(embeddings.len(), 2);
    assert_eq!(embeddings[0], vec![0.1, 0.2, 0.3]);
    assert_eq!(embeddings[1], vec![0.4, 0.5, 0.6]);
}

#[tokio::test]
async fn test_embed_batch_single_input() {
    let mock_server = create_mock_server().await;
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            [0.1, 0.2, 0.3]
        ])))
        .mount(&mock_server)
        .await;
    
    let client = InferenceClient::new(&mock_server.uri());
    let inputs = vec!["single test input".to_string()];
    let result = client.embed_batch(inputs).await;
    
    assert!(result.is_ok());
    let embeddings = result.unwrap();
    assert_eq!(embeddings.len(), 1);
    assert_eq!(embeddings[0], vec![0.1, 0.2, 0.3]);
}

#[tokio::test]
async fn test_embed_batch_server_error() {
    let mock_server = create_mock_server().await;
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(ResponseTemplate::new(500).set_body_string("Internal server error"))
        .mount(&mock_server)
        .await;
    
    let client = InferenceClient::new(&mock_server.uri());
    let inputs = vec!["test input".to_string()];
    let result = client.embed_batch(inputs).await;
    
    assert!(result.is_err());
    match result.unwrap_err() {
        ProxyError::ServiceUnavailable { message } => {
            assert!(message.contains("500"));
        }
        _ => panic!("Expected ServiceUnavailable error"),
    }
}

#[tokio::test]
async fn test_embed_batch_invalid_json_response() {
    let mock_server = create_mock_server().await;
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(ResponseTemplate::new(200).set_body_string("invalid json"))
        .mount(&mock_server)
        .await;
    
    let client = InferenceClient::new(&mock_server.uri());
    let inputs = vec!["test input".to_string()];
    let result = client.embed_batch(inputs).await;
    
    assert!(result.is_err());
    match result.unwrap_err() {
        ProxyError::SerializationError(_) => {},
        _ => panic!("Expected SerializationError"),
    }
}

#[tokio::test]
async fn test_embed_batch_connection_error() {
    let client = InferenceClient::new("http://localhost:99999");
    let inputs = vec!["test input".to_string()];
    let result = client.embed_batch(inputs).await;
    
    assert!(result.is_err());
    match result.unwrap_err() {
        ProxyError::InferenceError(_) => {},
        _ => panic!("Expected InferenceError"),
    }
}

#[tokio::test]
async fn test_embed_batch_timeout() {
    let mock_server = create_mock_server().await;
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_secs(35))
                .set_body_json(json!([[0.1, 0.2, 0.3]]))
        )
        .mount(&mock_server)
        .await;
    
    let client = InferenceClient::new(&mock_server.uri());
    let inputs = vec!["test input".to_string()];
    let result = client.embed_batch(inputs).await;
    
    assert!(result.is_err());
    match result.unwrap_err() {
        ProxyError::InferenceError(_) => {},
        _ => panic!("Expected InferenceError due to timeout"),
    }
}

#[tokio::test]
async fn test_embed_batch_large_input() {
    let mock_server = create_mock_server().await;
    let large_embeddings: Vec<Vec<f32>> = (0..100).map(|i| vec![i as f32; 384]).collect();
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!(large_embeddings)))
        .mount(&mock_server)
        .await;
    
    let client = InferenceClient::new(&mock_server.uri());
    let inputs: Vec<String> = (0..100).map(|i| format!("test input {}", i)).collect();
    let result = client.embed_batch(inputs).await;
    
    assert!(result.is_ok());
    let embeddings = result.unwrap();
    assert_eq!(embeddings.len(), 100);
    assert_eq!(embeddings[0].len(), 384);
}

#[tokio::test]
async fn test_embed_batch_request_format() {
    let mock_server = create_mock_server().await;
    
    Mock::given(method("POST"))
        .and(path("/embed"))
        .respond_with(ResponseTemplate::new(200)
            .set_body_json(json!([[0.1, 0.2, 0.3]]))
        )
        .mount(&mock_server)
        .await;
    
    let client = InferenceClient::new(&mock_server.uri());
    let inputs = vec!["test input".to_string()];
    let result = client.embed_batch(inputs).await;
    
    assert!(result.is_ok());
}