use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, SystemTime},
};

pub struct SlidingWindow {
    buckets: HashMap<u32, Bucket>,
    pub limit: usize,
    pub window_size: Duration,
}

impl SlidingWindow {
    pub fn new(limit: usize, window_size: Duration) -> Self {
        Self {
            buckets: HashMap::new(),
            limit: limit,
            window_size,
        }
    }

    pub fn rate_limit(&mut self, user_id: u32) -> bool {
        let now = SystemTime::now();

        let bucket = self.buckets.entry(user_id).or_insert(Bucket::new());

        bucket.evict_old(now - self.window_size);

        if bucket.current_count() == self.limit {
            return false;
        }

        bucket.record_request(now);
        true
    }
}

struct Bucket {
    requests: VecDeque<SystemTime>,
}

impl Bucket {
    pub fn new() -> Self {
        Self {
            requests: VecDeque::new(),
        }
    }

    pub fn current_count(&self) -> usize {
        self.requests.len()
    }

    pub fn record_request(&mut self, time: SystemTime) {
        self.requests.push_back(time);
    }

    pub fn evict_old(&mut self, time: SystemTime) {
        while let Some(request) = self.requests.front()
            && *request <= time
        {
            self.requests.pop_front();
        }
    }
}
