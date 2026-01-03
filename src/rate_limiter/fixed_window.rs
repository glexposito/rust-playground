use std::{
    collections::HashMap,
    time::{Duration, SystemTime},
};

pub struct FixedWindow {
    buckets: HashMap<u32, Bucket>,
    pub limit: usize,
    pub window_size: Duration,
}

impl FixedWindow {
    pub fn new(limit: usize, window_size: Duration) -> Self {
        Self {
            buckets: HashMap::new(),
            limit: limit,
            window_size,
        }
    }

    pub fn rate_limit(&mut self, user_id: u32) -> bool {
        let now = SystemTime::now();

        let bucket = self.buckets.entry(user_id).or_insert(Bucket::new(now));

        if now > bucket.start_time + self.window_size {
            bucket.reset(now);
        }

        if bucket.count == self.limit {
            return false;
        }

        bucket.count += 1;
        true
    }
}

struct Bucket {
    start_time: SystemTime,
    count: usize,
}

impl Bucket {
    pub fn new(time: SystemTime) -> Self {
        Self {
            start_time: time,
            count: 0,
        }
    }

    pub fn reset(&mut self, time: SystemTime) {
        self.count = 0;
        self.start_time = time;
    }
}
