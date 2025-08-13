use crate::api::handlers::{
    embed::{embed_single_handler, embed_batch_handler, AppState},
    health::health_handler,
    stats::stats_handler,
};
use crate::api::middleware::request_id;
use crate::core::batch::BatchProcessor;
use crate::core::config::Config;
use axum::{
    middleware,
    response::Json,
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing::{info, warn};

pub struct Server {
    config: Config,
    batch_processor: Arc<BatchProcessor>,
}

impl Server {
    pub fn new(config: Config, batch_processor: Arc<BatchProcessor>) -> Self {
        Self {
            config,
            batch_processor,
        }
    }

    pub async fn serve(self, addr: SocketAddr) -> anyhow::Result<()> {
        let app = self.create_router();

        let listener = tokio::net::TcpListener::bind(addr).await?;
        info!("Server starting on {}", addr);

        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await?;
        
        info!("Server shut down gracefully");
        Ok(())
    }

    pub fn create_router(self) -> Router {
        let state = AppState {
            batch_processor: self.batch_processor,
            start_time: std::time::Instant::now(),
            config: self.config,
        };

        Router::new()
            .route("/", get(root_handler))
            .route("/health", get(health_handler))
            .route("/stats", get(stats_handler))
            .route("/embed", post(embed_single_handler))
            .route("/embed/batch", post(embed_batch_handler))
            .layer(
                ServiceBuilder::new()
                    .layer(TraceLayer::new_for_http())
                    .layer(CorsLayer::permissive()),
            )
            .layer(middleware::from_fn(request_id::add_request_id))
            .with_state(Arc::new(state))
    }
}

async fn root_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "service": "qdrant-challenge",
        "version": "0.1.0",
        "description": "Auto-batching proxy for text embedding inference",
        "endpoints": {
            "/": "Service information",
            "/health": "Health check",
            "/stats": "Service statistics", 
            "/embed": "Single text embedding (auto-batched internally)",
            "/embed/batch": "Multiple text embeddings in one request"
        }
    }))
}

pub fn create_app(batch_processor: Arc<BatchProcessor>) -> Router {
    let config = Config::default();
    let server = Server::new(config, batch_processor);
    server.create_router()
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            warn!("Ctrl+C received, shutting down");
        },
        _ = terminate => {
            warn!("SIGTERM received, shutting down");
        },
    }
}