use algorithms::rate_limiter::fixed_window::FixedWindow;
use algorithms::rate_limiter::sliding_window::SlidingWindow;
use algorithms::rate_limiter::token_bucket::TokenBucket;
use std::thread;
use std::time::Duration;

#[test]
fn test_fixed_window() {
    let mut rate_limiter = FixedWindow::new(3, Duration::from_millis(50));

    for _ in 0..3 {
        assert!(rate_limiter.rate_limit(1));
    }

    assert!(!rate_limiter.rate_limit(1));
    thread::sleep(Duration::from_millis(60));
    assert!(rate_limiter.rate_limit(1));
}

#[test]
fn test_sliding_window() {
    let mut rate_limiter = SlidingWindow::new(3, Duration::from_millis(50));
    assert!(rate_limiter.rate_limit(1));
    thread::sleep(Duration::from_millis(20));
    assert!(rate_limiter.rate_limit(1));
    thread::sleep(Duration::from_millis(20));
    assert!(rate_limiter.rate_limit(1));
    assert!(!rate_limiter.rate_limit(1));
    thread::sleep(Duration::from_millis(20));
    assert!(rate_limiter.rate_limit(1));
}

#[test]
fn test_token_bucket() {
    let mut rate_limiter = TokenBucket::new(3, Duration::from_millis(60));
    assert!(rate_limiter.rate_limit(1));
    assert!(rate_limiter.rate_limit(1));
    assert!(rate_limiter.rate_limit(1));
    assert!(!rate_limiter.rate_limit(1));
    thread::sleep(Duration::from_millis(20));
    assert!(rate_limiter.rate_limit(1));
    assert!(!rate_limiter.rate_limit(1));
}
