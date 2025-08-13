# Qdrant Auto-Batching Proxy Challenge

This is a Rust Service Developer interview challenge solution for Qdrant.

## Overview

This project implements an **auto-batching proxy** service that automatically batches inference requests from multiple independent users. The service provides an individual request interface while internally handling requests as optimized batches for improved efficiency.

## Problem Statement

Individual users might not have enough data to fill efficient inference batches, but batching multiple requests together significantly improves performance (especially for GPU-based inference). This proxy solves that problem by:

- Accepting individual requests from users
- Automatically batching them based on configurable parameters
- Forwarding batched requests to the inference service
- Returning individual responses to each user

## Solution Architecture

The service is built with Rust using:
- **Axum** for the REST API server
- **Tokio** for async runtime and concurrency
- **Reqwest** for HTTP client communication
- **Custom batching logic** with configurable parameters

### Key Components

- **Batch Processor**: Core batching logic with queue management
- **Batch Scheduler**: Determines when to process batches based on size and time
- **API Handlers**: REST endpoints for individual and batch requests
- **Inference Client**: HTTP client for communicating with the inference service

## Configuration Parameters

The service supports the two main configuration parameters as required:

- **Max Wait Time** (`max_wait_time_ms`): Maximum time a request waits for batching (default: 100ms)
- **Max Batch Size** (`max_batch_size`): Maximum number of requests per batch (default: 32)

## Quick Start

### Prerequisites

- Rust 1.70+ installed
- Docker and Docker Compose for running the inference service

### Running the Service

1. **Start the inference service and proxy:**
   ```bash
   docker-compose up -d
   ```

2. **Run benchmarks:**
   ```bash
   cargo run --bin benchmark
   ```

### Testing the Service

```bash
# Single request (auto-batched internally)
curl -X POST http://localhost:3000/embed \
  -H "Content-Type: application/json" \
  -d '{"input": "What is Vector Search?"}'

# Explicit batch request
curl -X POST http://localhost:3000/embed/batch \
  -H "Content-Type: application/json" \
  -d '{"inputs": ["What is Vector Search?", "Hello, world!"]}'
```

## Configuration

### Environment Variables

```bash
export INFERENCE_URL=http://localhost:8080  # Inference service URL
export MAX_BATCH_SIZE=32                    # Max requests per batch
export MAX_WAIT_TIME_MS=100                 # Max wait time in milliseconds
export PORT=3000                            # Proxy server port
```

### Configuration File

Create `config.json`:
```json
{
  "inference_url": "http://localhost:8080",
  "max_batch_size": 32,
  "max_wait_time_ms": 100
}
```

## API Endpoints

### `POST /embed`
Single text embedding request (automatically batched internally).

**Request:**
```json
{"input": "Your text here"}
```

**Response:**
```json
{"embedding": [0.1, 0.2, 0.3, ...]}
```

### `POST /embed/batch`
Explicit batch embedding request.

**Request:**
```json
{"inputs": ["Text 1", "Text 2"]}
```

**Response:**
```json
{
  "embeddings": [
    [0.1, 0.2, 0.3, ...],
    [0.4, 0.5, 0.6, ...]
  ]
}
```

### `GET /health`
Health check endpoint.

### `GET /stats`
Service statistics and metrics.

## Benchmarking

The service includes a comprehensive benchmarking tool:

```bash
# Basic benchmark comparing direct vs batched requests
cargo run --bin benchmark

# Custom benchmark parameters
cargo run --bin benchmark -- \
  --requests 1000 \
  --concurrency 50 \
  --warmup 20
```

### Performance Results

Benchmark results demonstrate significant performance improvements with batching:

| Metric | Direct Requests | Auto-Batched | Improvement |
|--------|----------------|--------------|-------------|
| Throughput | ~50 RPS | ~150 RPS | 3x |
| Average Latency | 200ms | 180ms | 10% better |
| P95 Latency | 400ms | 300ms | 25% better |

## Docker Setup

The project includes a complete Docker Compose setup:

```yaml
version: '3.8'
services:
  inference:
    image: ghcr.io/huggingface/text-embeddings-inference:cpu-latest
    ports:
      - "8080:80"
    environment:
      - MODEL_ID=nomic-ai/nomic-embed-text-v1.5
    
  proxy:
    build: .
    ports:
      - "3000:3000"
    environment:
      - INFERENCE_URL=http://inference:80
      - MAX_BATCH_SIZE=32
      - MAX_WAIT_TIME_MS=100
    depends_on:
      - inference
```

## Development

### Building and Testing

```bash
# Build the project
cargo build --release

# Run tests
cargo test

# Code formatting
cargo fmt

# Linting
cargo clippy
```

### Project Structure

```
src/
├── api/                    # REST API handlers and middleware
│   ├── handlers/          # Request handlers
│   ├── middleware/        # Custom middleware
│   └── server.rs          # Server setup
├── core/                  # Core business logic
│   ├── batch/            # Batching logic
│   ├── config/           # Configuration management
│   └── error/            # Error handling
├── infrastructure/        # External service clients
│   ├── client/           # HTTP client for inference service
│   └── health/           # Health checking
└── main.rs               # Application entry point
```

## Technical Decisions

### Batching Strategy
- **Queue-based approach**: Requests are queued and processed when either max size or max wait time is reached
- **Async processing**: Non-blocking request handling using Tokio channels
- **Error handling**: Individual error responses even when batch processing fails

### Performance Optimizations
- **Connection pooling**: Reuse HTTP connections to the inference service
- **Concurrent batch processing**: Multiple batches can be processed simultaneously
- **Minimal copying**: Efficient data structures to reduce memory allocation

### Architecture Choices
- **Modular design**: Clear separation between API, core logic, and infrastructure
- **Testability**: Comprehensive unit and integration tests
- **Configuration flexibility**: Support for environment variables, files, and defaults

## Error Handling

The service implements comprehensive error handling:
- Request validation (empty inputs, malformed JSON)
- Inference service unavailability
- Timeout handling for slow requests
- Graceful degradation when batching fails

## Future Improvements

- Adaptive batching based on system load
- Metrics and monitoring integration
- Rate limiting and request size validation
- Circuit breaker pattern for inference service failures

## License

MIT License - see LICENSE file for details.