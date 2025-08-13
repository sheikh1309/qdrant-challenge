pub mod api;
pub mod core;
pub mod infrastructure;

pub use api::{create_app, server::Server};
pub use core::{
    batch::BatchProcessor,
    config::Config,
    error::{ProxyError, ProxyResult},
};
pub use infrastructure::health;
pub use infrastructure::client::{InferenceClient, IndividualRequest};

pub mod utils;