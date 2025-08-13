use thiserror::Error;

#[derive(Error, Debug, Clone)]
pub enum ProxyError {
    #[error("Inference service error: {0}")]
    InferenceError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Timeout error: Request timed out after {timeout_ms}ms")]
    TimeoutError { timeout_ms: u64 },

    #[error("Batch processing error: {message}")]
    BatchError { message: String },

    #[error("Invalid request: {message}")]
    InvalidRequest { message: String },

    #[error("Service unavailable: {message}")]
    ServiceUnavailable { message: String },
}

pub type ProxyResult<T> = Result<T, ProxyError>;