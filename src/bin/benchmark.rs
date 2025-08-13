use anyhow::Result;
use clap::Parser;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::time::sleep;

#[derive(Parser, Debug)]
#[command(name = "benchmark")]
#[command(about = "Advanced benchmark tool for auto-batching proxy service")]
#[command(version)]
struct Args {
    #[arg(long, default_value = "http://localhost:8080")]
    inference_url: String,

    #[arg(long, default_value = "http://localhost:3000")]
    proxy_url: String,

    #[arg(short, long, default_value = "100")]
    requests: usize,

    #[arg(short, long, default_value = "10")]
    concurrency: usize,

    #[arg(long, default_value = "10")]
    warmup: usize,

    #[arg(short, long, default_value = "text")]
    output: String,

    #[arg(long, default_value = "300")]
    timeout: u64,

    #[arg(long)]
    proxy_only: bool,

    #[arg(long)]
    test_data_file: Option<String>,

    #[arg(long, default_value = "0")]
    request_delay_ms: u64,
}

#[derive(Serialize, Deserialize, Debug)]
struct EmbedRequest {
    input: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct EmbedResponse {
    embedding: Vec<f32>,
}

#[derive(Debug, Clone)]
struct RequestResult {
    duration: Duration,
    success: bool,
    error: Option<String>,
    response_size: usize,
    request_id: usize,
}

#[derive(Debug, Serialize)]
struct BenchmarkResults {
    service_name: String,
    total_requests: usize,
    successful_requests: usize,
    failed_requests: usize,
    total_duration: Duration,
    requests_per_second: f64,
    avg_latency_ms: f64,
    median_latency_ms: f64,
    p95_latency_ms: f64,
    p99_latency_ms: f64,
    min_latency_ms: f64,
    max_latency_ms: f64,
    success_rate: f64,
    avg_response_size: f64,
    throughput_mb_per_sec: f64,
}

impl BenchmarkResults {
    fn new(service_name: String, results: &[RequestResult], total_duration: Duration) -> Self {
        let successful_results: Vec<_> = results.iter().filter(|r| r.success).collect();
        let mut durations: Vec<Duration> = successful_results.iter().map(|r| r.duration).collect();
        durations.sort();

        let total_requests = results.len();
        let successful_requests = successful_results.len();
        let failed_requests = total_requests - successful_requests;

        let requests_per_second = successful_requests as f64 / total_duration.as_secs_f64();
        let success_rate = successful_requests as f64 / total_requests as f64;

        let avg_latency_ms = if successful_requests > 0 {
            durations.iter().map(|d| d.as_secs_f64() * 1000.0).sum::<f64>() / successful_requests as f64
        } else {
            0.0
        };

        let median_latency_ms = if !durations.is_empty() {
            durations[durations.len() / 2].as_secs_f64() * 1000.0
        } else {
            0.0
        };

        let p95_latency_ms = if !durations.is_empty() {
            durations[(durations.len() as f64 * 0.95) as usize].as_secs_f64() * 1000.0
        } else {
            0.0
        };

        let p99_latency_ms = if !durations.is_empty() {
            durations[(durations.len() as f64 * 0.99) as usize].as_secs_f64() * 1000.0
        } else {
            0.0
        };

        let min_latency_ms = durations.first().map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0);
        let max_latency_ms = durations.last().map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0);

        let avg_response_size = if successful_requests > 0 {
            successful_results.iter().map(|r| r.response_size).sum::<usize>() as f64 / successful_requests as f64
        } else {
            0.0
        };

        let total_bytes = successful_results.iter().map(|r| r.response_size).sum::<usize>() as f64;
        let throughput_mb_per_sec = (total_bytes / (1024.0 * 1024.0)) / total_duration.as_secs_f64();

        Self {
            service_name,
            total_requests,
            successful_requests,
            failed_requests,
            total_duration,
            requests_per_second,
            avg_latency_ms,
            median_latency_ms,
            p95_latency_ms,
            p99_latency_ms,
            min_latency_ms,
            max_latency_ms,
            success_rate,
            avg_response_size,
            throughput_mb_per_sec,
        }
    }

    fn print_text(&self) {
        println!("\n=== {} Benchmark Results ===", self.service_name);
        println!("Total Requests:      {}", self.total_requests);
        println!("Successful:          {}", self.successful_requests);
        println!("Failed:              {}", self.failed_requests);
        println!("Success Rate:        {:.2}%", self.success_rate * 100.0);
        println!("Total Duration:      {:.2}s", self.total_duration.as_secs_f64());
        println!("Requests/Second:     {:.2}", self.requests_per_second);
        println!("Throughput:          {:.2} MB/s", self.throughput_mb_per_sec);
        println!();
        println!("Latency Statistics:");
        println!("  Average:           {:.2}ms", self.avg_latency_ms);
        println!("  Median:            {:.2}ms", self.median_latency_ms);
        println!("  95th Percentile:   {:.2}ms", self.p95_latency_ms);
        println!("  99th Percentile:   {:.2}ms", self.p99_latency_ms);
        println!("  Min:               {:.2}ms", self.min_latency_ms);
        println!("  Max:               {:.2}ms", self.max_latency_ms);
        println!();
        println!("Response Size:       {:.0} bytes (avg)", self.avg_response_size);
    }

    fn print_csv_header() {
        println!("service,total_requests,successful_requests,failed_requests,success_rate,total_duration_s,requests_per_second,throughput_mb_per_sec,avg_latency_ms,median_latency_ms,p95_latency_ms,p99_latency_ms,min_latency_ms,max_latency_ms,avg_response_size");
    }

    fn print_csv(&self) {
        println!("{},{},{},{},{:.4},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.0}",
                 self.service_name,
                 self.total_requests,
                 self.successful_requests,
                 self.failed_requests,
                 self.success_rate,
                 self.total_duration.as_secs_f64(),
                 self.requests_per_second,
                 self.throughput_mb_per_sec,
                 self.avg_latency_ms,
                 self.median_latency_ms,
                 self.p95_latency_ms,
                 self.p99_latency_ms,
                 self.min_latency_ms,
                 self.max_latency_ms,
                 self.avg_response_size);
    }
}

struct BenchmarkRunner {
    client: Client,
    semaphore: Arc<Semaphore>,
    request_delay: Duration,
}

impl BenchmarkRunner {
    fn new(concurrency: usize, timeout: Duration, request_delay: Duration) -> Self {
        let client = Client::builder()
            .timeout(timeout)
            .user_agent("auto-batching-proxy-benchmark/0.1.0")
            .build()
            .expect("Failed to create HTTP client");

        let semaphore = Arc::new(Semaphore::new(concurrency));

        Self { 
            client, 
            semaphore,
            request_delay,
        }
    }

    async fn send_request(&self, url: &str, input: &str, request_id: usize) -> RequestResult {
        let _permit = self.semaphore.acquire().await.unwrap();
        
        if !self.request_delay.is_zero() {
            sleep(self.request_delay).await;
        }
        
        let request = EmbedRequest {
            input: input.to_string(),
        };

        let start = Instant::now();
        
        match self.client
            .post(format!("{}/embed", url))
            .json(&request)
            .send()
            .await
        {
            Ok(response) => {
                let status = response.status();
                match response.json::<EmbedResponse>().await {
                    Ok(embed_response) => {
                        let duration = start.elapsed();
                        RequestResult {
                            duration,
                            success: status.is_success(),
                            error: None,
                            response_size: embed_response.embedding.len() * 4,
                            request_id,
                        }
                    }
                    Err(e) => RequestResult {
                        duration: start.elapsed(),
                        success: false,
                        error: Some(format!("JSON parse error: {}", e)),
                        response_size: 0,
                        request_id,
                    },
                }
            }
            Err(e) => RequestResult {
                duration: start.elapsed(),
                success: false,
                error: Some(format!("Request error: {}", e)),
                response_size: 0,
                request_id,
            },
        }
    }

    async fn run_benchmark(&self, url: &str, requests: usize, test_data: &[String]) -> Result<BenchmarkResults> {
        let mut tasks = Vec::new();
        let start_time = Instant::now();

        println!("Starting {} requests with {} concurrency...", requests, self.semaphore.available_permits());

        for i in 0..requests {
            let input = &test_data[i % test_data.len()];
            let task = self.send_request(url, input, i);
            tasks.push(task);
        }

        let results = futures::future::join_all(tasks).await;
        let total_duration = start_time.elapsed();

        let service_name = if url.contains("3000") { "Proxy" } else { "Direct" }.to_string();
        Ok(BenchmarkResults::new(service_name, &results, total_duration))
    }

    async fn warmup(&self, url: &str, warmup_requests: usize, test_data: &[String]) -> Result<()> {
        if warmup_requests == 0 {
            return Ok(());
        }

        println!("Warming up {} with {} requests...", 
                 if url.contains("3000") { "proxy service" } else { "inference service" }, 
                 warmup_requests);

        let mut tasks = Vec::new();
        for i in 0..warmup_requests {
            let input = &test_data[i % test_data.len()];
            let task = self.send_request(url, input, i);
            tasks.push(task);
        }

        let results = futures::future::join_all(tasks).await;
        let successful = results.iter().filter(|r| r.success).count();
        println!("Warmup completed: {}/{} successful", successful, warmup_requests);
        Ok(())
    }
}

async fn check_service_health(client: &Client, url: &str, service_name: &str) -> Result<()> {
    println!("Checking {} health at {}...", service_name, url);
    
    match client.get(format!("{}/health", url)).send().await {
        Ok(response) if response.status().is_success() => {
            println!("✓ {} is healthy", service_name);
            Ok(())
        }
        Ok(response) => {
            anyhow::bail!("✗ {} health check failed: HTTP {}", service_name, response.status());
        }
        Err(e) => {
            anyhow::bail!("✗ {} health check failed: {}", service_name, e);
        }
    }
}

fn load_test_data(file_path: Option<String>) -> Result<Vec<String>> {
    if let Some(path) = file_path {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read test data file: {}", path))?;
        
        let lines: Vec<String> = content
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.trim().to_string())
            .collect();
        
        if lines.is_empty() {
            anyhow::bail!("Test data file is empty or contains no valid lines");
        }
        
        println!("Loaded {} test inputs from {}", lines.len(), path);
        Ok(lines)
    } else {
        Ok(generate_default_test_data())
    }
}

fn generate_default_test_data() -> Vec<String> {
    vec![
        "The quick brown fox jumps over the lazy dog.".to_string(),
        "Artificial intelligence is transforming the world of technology.".to_string(),
        "Rust is a systems programming language focused on safety and performance.".to_string(),
        "Vector databases enable semantic search and similarity matching.".to_string(),
        "Machine learning models require efficient inference infrastructure.".to_string(),
        "Distributed systems need careful design for scalability and reliability.".to_string(),
        "Async programming in Rust provides excellent performance for I/O operations.".to_string(),
        "Embeddings capture semantic meaning in high-dimensional vector spaces.".to_string(),
        "Batching requests can significantly improve throughput in ML systems.".to_string(),
        "Open source software drives innovation in the technology industry.".to_string(),
        "Performance optimization requires understanding both hardware and software.".to_string(),
        "Microservices architecture enables independent scaling and deployment.".to_string(),
        "Error handling in Rust prevents many common programming mistakes.".to_string(),
        "Container orchestration simplifies deployment and management of services.".to_string(),
        "Monitoring and observability are crucial for production systems.".to_string(),
        "Load balancing distributes traffic across multiple service instances.".to_string(),
        "Caching strategies can dramatically reduce response times.".to_string(),
        "Database optimization involves indexing, query tuning, and schema design.".to_string(),
        "Security considerations must be integrated throughout the development process.".to_string(),
        "Continuous integration and deployment enable rapid software delivery.".to_string(),
    ]
}

use anyhow::Context;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    println!("🚀 Auto-Batching Proxy Advanced Benchmark Tool");
    println!("===============================================");
    println!("Inference URL: {}", args.inference_url);
    println!("Proxy URL:     {}", args.proxy_url);
    println!("Requests:      {}", args.requests);
    println!("Concurrency:   {}", args.concurrency);
    println!("Warmup:        {}", args.warmup);
    println!("Timeout:       {}s", args.timeout);
    println!("Request Delay: {}ms", args.request_delay_ms);
    println!("Proxy Only:    {}", args.proxy_only);
    println!();

    let timeout = Duration::from_secs(args.timeout);
    let request_delay = Duration::from_millis(args.request_delay_ms);
    let client = Client::builder().timeout(timeout).build()?;
    
    let test_data = load_test_data(args.test_data_file)?;
    
    if !args.proxy_only {
        check_service_health(&client, &args.inference_url, "Inference service").await?;
    }
    check_service_health(&client, &args.proxy_url, "Proxy service").await?;
    
    let runner = BenchmarkRunner::new(args.concurrency, timeout, request_delay);
    
    if args.warmup > 0 {
        if !args.proxy_only {
            runner.warmup(&args.inference_url, args.warmup, &test_data).await?;
        }
        runner.warmup(&args.proxy_url, args.warmup, &test_data).await?;
        println!();
    }
    
    let mut results = Vec::new();
    
    if !args.proxy_only {
        println!("🔥 Benchmarking inference service (direct)...");
        let inference_results = runner.run_benchmark(&args.inference_url, args.requests, &test_data).await?;
        results.push(inference_results);
        
        sleep(Duration::from_secs(2)).await;
    }
    
    println!("🔥 Benchmarking proxy service (batched)...");
    let proxy_results = runner.run_benchmark(&args.proxy_url, args.requests, &test_data).await?;
    results.push(proxy_results);
    
    match args.output.as_str() {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&results)?);
        }
        "csv" => {
            BenchmarkResults::print_csv_header();
            for result in &results {
                result.print_csv();
            }
        }
        _ => {
            for result in &results {
                result.print_text();
            }
            
            if results.len() == 2 {
                let inference_results = &results[0];
                let proxy_results = &results[1];
                
                println!("\n=== Performance Comparison ===");
                let throughput_improvement = (proxy_results.requests_per_second / inference_results.requests_per_second - 1.0) * 100.0;
                let latency_change = (proxy_results.avg_latency_ms / inference_results.avg_latency_ms - 1.0) * 100.0;
                
                println!("Throughput Improvement: {:.1}%", throughput_improvement);
                println!("Average Latency Change: {:.1}%", latency_change);
                println!("Proxy Success Rate:     {:.1}%", proxy_results.success_rate * 100.0);
                println!("Direct Success Rate:    {:.1}%", inference_results.success_rate * 100.0);
                
                if throughput_improvement > 0.0 {
                    println!("✓ Proxy service shows better throughput!");
                } else {
                    println!("⚠ Direct service has better throughput");
                }
                
                if proxy_results.success_rate >= inference_results.success_rate {
                    println!("✓ Proxy service maintains reliability!");
                } else {
                    println!("⚠ Proxy service has lower success rate");
                }
            }
        }
    }
    
    Ok(())
}

