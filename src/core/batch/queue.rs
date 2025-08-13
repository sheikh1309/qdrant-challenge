use crate::infrastructure::client::IndividualRequest;
use std::collections::VecDeque;
use std::time::Instant;

#[derive(Debug)]
pub struct BatchQueue {
    requests: VecDeque<IndividualRequest>,
    oldest_request_time: Option<Instant>,
}

impl BatchQueue {
    pub fn new() -> Self {
        Self {
            requests: VecDeque::new(),
            oldest_request_time: None,
        }
    }

    pub fn add_request(&mut self, request: IndividualRequest) {
        if self.requests.is_empty() {
            self.oldest_request_time = Some(Instant::now());
        }
        self.requests.push_back(request);
    }

    pub fn take_batch(&mut self) -> Vec<IndividualRequest> {
        let batch = self.requests.drain(..).collect();
        self.oldest_request_time = None;
        batch
    }

    pub fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }

    pub fn len(&self) -> usize {
        self.requests.len()
    }

    pub fn oldest_request_age(&self) -> Option<std::time::Duration> {
        self.oldest_request_time.map(|time| time.elapsed())
    }
}