use std::{
    collections::HashMap,
    time::{Duration, SystemTime},
};

pub struct TokenBucket {
    buckets: HashMap<u32, Bucket>,
    pub limit: usize,
    pub window_size: Duration,
}

impl TokenBucket {
    pub fn new(limit: usize, window_size: Duration) -> Self {
        Self {
            buckets: HashMap::new(),
            limit: limit,
            window_size,
        }
    }

    pub fn rate_limit(&mut self, user_id: u32) -> bool {
        let now = SystemTime::now();

        let max_tokens = self.limit as f32;

        let bucket = self
            .buckets
            .entry(user_id)
            .or_insert(Bucket::new(now, max_tokens));

        let refill_rate = max_tokens / self.window_size.as_secs_f32();

        bucket.refill_bucket(refill_rate, max_tokens, now);

        if !bucket.can_consume_token() {
            return false;
        }

        bucket.consume_token(now);
        true
    }
}

struct Bucket {
    last_update: SystemTime,
    tokens: f32,
}

impl Bucket {
    pub fn new(time: SystemTime, tokens: f32) -> Self {
        Self {
            last_update: time,
            tokens: tokens,
        }
    }

    pub fn can_consume_token(&self) -> bool {
        self.tokens >= 1.0
    }

    pub fn consume_token(&mut self, time: SystemTime) {
        self.last_update = time;
        self.tokens -= 1.0;
    }

    pub fn refill_bucket(&mut self, rate: f32, max_tokens: f32, time: SystemTime) {
        let elapsed = time
            .duration_since(self.last_update)
            .unwrap_or(Duration::ZERO);
        let new_tokens = elapsed.as_secs_f32() * rate;

        self.tokens = (self.tokens + new_tokens).min(max_tokens);
        self.last_update = time;
    }
}
