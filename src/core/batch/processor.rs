use crate::core::batch::{queue::BatchQueue, scheduler::BatchScheduler};
use crate::core::config::Config;
use crate::core::error::{ProxyError, ProxyResult};
use crate::infrastructure::client::{IndividualRequest, InferenceClient};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, Mutex};
use tracing::{debug, error, info, warn};
use uuid::Uuid;

#[derive(Debug)]
pub struct BatchProcessor {
    config: Config,
    client: Arc<InferenceClient>,
    request_sender: mpsc::UnboundedSender<IndividualRequest>,
    request_receiver: Arc<Mutex<mpsc::UnboundedReceiver<IndividualRequest>>>,
}

impl BatchProcessor {
    pub fn new(config: Config, client: Arc<InferenceClient>) -> Self {
        let (request_sender, request_receiver) = mpsc::unbounded_channel();

        Self {
            config,
            client,
            request_sender,
            request_receiver: Arc::new(Mutex::new(request_receiver)),
        }
    }

    
    pub async fn start(&self) {
        let config = self.config.clone();
        let client = self.client.clone();
        let receiver = self.request_receiver.clone();

        tokio::spawn(async move {
            Self::batch_processing_loop(config, client, receiver).await;
        });

        info!("Batch processor started");
    }

    
    async fn batch_processing_loop(
        config: Config,
        client: Arc<InferenceClient>,
        receiver: Arc<Mutex<mpsc::UnboundedReceiver<IndividualRequest>>>,
    ) {
        let mut batch_queue = BatchQueue::new();
        let mut ticker = tokio::time::interval(BatchScheduler::processing_interval());

        loop {
            tokio::select! {
                
                _ = ticker.tick() => {
                    
                    let mut receiver_guard = receiver.lock().await;
                    while let Ok(request) = receiver_guard.try_recv() {
                        debug!("Received new request: {}", request.id);
                        batch_queue.add_request(request);
                    }
                    drop(receiver_guard);

                    
                    if !batch_queue.is_empty() && BatchScheduler::should_process_batch(&batch_queue, &config) {
                        let batch = batch_queue.take_batch();
                        let batch_size = batch.len();
                        
                        info!("Processing batch of {} requests", batch_size);
                        
                        
                        let client_clone = client.clone();
                        tokio::spawn(async move {
                            Self::process_batch(client_clone, batch).await;
                        });
                    }
                }
            }
        }
    }

    
    async fn process_batch(client: Arc<InferenceClient>, batch: Vec<IndividualRequest>) {
        let batch_id = Uuid::new_v4();
        let batch_size = batch.len();
        let start_time = Instant::now();

        debug!("Starting batch processing for batch {} with {} requests", batch_id, batch_size);

        
        let inputs: Vec<String> = batch.iter().map(|req| req.input.clone()).collect();
        let senders: Vec<_> = batch.into_iter().map(|req| (req.id, req.response_sender)).collect();

        
        match client.embed_batch(inputs).await {
            Ok(embeddings) => {
                let processing_time = start_time.elapsed();
                info!(
                    "Batch {} completed successfully in {:?} ({} requests)",
                    batch_id, processing_time, batch_size
                );

                
                if embeddings.len() != senders.len() {
                    error!(
                        "Mismatch between embeddings count ({}) and requests count ({})",
                        embeddings.len(),
                        senders.len()
                    );

                    
                    for (request_id, sender) in senders {
                        let error = ProxyError::BatchError {
                            message: "Embedding count mismatch".to_string(),
                        };
                        if sender.send(Err(error)).is_err() {
                            warn!("Failed to send error response for request {}", request_id);
                        }
                    }
                } else {
                    
                    for ((request_id, sender), embedding) in senders.into_iter().zip(embeddings) {
                        if sender.send(Ok(embedding)).is_err() {
                            warn!("Failed to send response for request {}", request_id);
                        }
                    }
                }
            }
            Err(error) => {
                let processing_time = start_time.elapsed();
                error!(
                    "Batch {} failed after {:?}: {}",
                    batch_id, processing_time, error
                );

                
                for (request_id, sender) in senders {
                    if sender.send(Err(error.clone())).is_err() {
                        warn!("Failed to send error response for request {}", request_id);
                    }
                }
            }
        }
    }

    
    pub async fn submit_request(&self, input: String) -> ProxyResult<Vec<f32>> {
        let request_id = Uuid::new_v4();
        let (response_sender, response_receiver) = tokio::sync::oneshot::channel();

        let request = IndividualRequest {
            id: request_id,
            input,
            response_sender,
        };

        
        self.request_sender.send(request).map_err(|_| {
            ProxyError::ServiceUnavailable {
                message: "Batch processor is not available".to_string(),
            }
        })?;

        debug!("Submitted request {} for batch processing", request_id);

        
        let timeout_duration = Duration::from_millis(self.config.max_wait_time_ms * 2 + 5000); 
        
        match tokio::time::timeout(timeout_duration, response_receiver).await {
            Ok(Ok(result)) => {
                debug!("Received response for request {}", request_id);
                result
            }
            Ok(Err(_)) => {
                error!("Response channel closed for request {}", request_id);
                Err(ProxyError::BatchError {
                    message: "Response channel closed".to_string(),
                })
            }
            Err(_) => {
                error!("Request {} timed out", request_id);
                Err(ProxyError::TimeoutError {
                    timeout_ms: timeout_duration.as_millis() as u64,
                })
            }
        }
    }

    pub async fn process_batch_direct(&self, inputs: Vec<String>) -> ProxyResult<Vec<Vec<f32>>> {
        if inputs.is_empty() {
            return Ok(vec![]);
        }

        info!("Processing direct batch with {} inputs", inputs.len());
        
        self.client.embed_batch(inputs).await
    }
}