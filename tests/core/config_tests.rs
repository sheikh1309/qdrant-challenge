use qdrant_challenge::Config;

#[test]
fn test_config_default() {
    let config = Config::default();
    assert_eq!(config.max_batch_size, 32);
    assert_eq!(config.max_wait_time_ms, 100);
    assert_eq!(config.inference_url, "http://localhost:8080");
}

#[test]
fn test_config_validation_valid() {
    let config = Config {
        max_batch_size: 16,
        max_wait_time_ms: 50,
        inference_url: "http://localhost:8080".to_string(),
    };
    assert!(config.validate().is_ok());
}

#[test]
fn test_config_validation_invalid_batch_size() {
    let config = Config {
        max_batch_size: 0,
        max_wait_time_ms: 100,
        inference_url: "http://localhost:8080".to_string(),
    };
    assert!(config.validate().is_err());
}

#[test]
fn test_config_validation_invalid_wait_time() {
    let config = Config {
        max_batch_size: 32,
        max_wait_time_ms: 0,
        inference_url: "http://localhost:8080".to_string(),
    };
    assert!(config.validate().is_err());
}

#[test]
fn test_config_validation_empty_url() {
    let config = Config {
        max_batch_size: 32,
        max_wait_time_ms: 100,
        inference_url: "".to_string(),
    };
    assert!(config.validate().is_err());
}

#[test]
fn test_config_serialization() {
    let config = Config::default();
    let json = serde_json::to_string(&config).unwrap();
    let deserialized: Config = serde_json::from_str(&json).unwrap();
    
    assert_eq!(config.max_batch_size, deserialized.max_batch_size);
    assert_eq!(config.max_wait_time_ms, deserialized.max_wait_time_ms);
    assert_eq!(config.inference_url, deserialized.inference_url);
}