use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const DEFAULT_SEARCH_BURST: u32 = 120;
const DEFAULT_SEARCH_WINDOW: Duration = Duration::from_secs(60);

#[derive(Clone, Debug)]
pub struct RateLimiter {
    inner: Arc<Mutex<RateLimiterState>>,
    max_requests: u32,
    window: Duration,
}

#[derive(Debug, Default)]
struct RateLimiterState {
    buckets: HashMap<String, Bucket>,
}

#[derive(Clone, Copy, Debug)]
struct Bucket {
    count: u32,
    window_started: Instant,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(DEFAULT_SEARCH_BURST, DEFAULT_SEARCH_WINDOW)
    }
}

impl RateLimiter {
    pub fn new(max_requests: u32, window: Duration) -> Self {
        Self {
            inner: Arc::new(Mutex::new(RateLimiterState::default())),
            max_requests,
            window,
        }
    }

    pub fn check_user(&self, user_id: &str) -> bool {
        self.check(&format!("user:{user_id}"))
    }

    pub fn check_ip(&self, ip: &str) -> bool {
        self.check(&format!("ip:{ip}"))
    }

    fn check(&self, key: &str) -> bool {
        let now = Instant::now();
        let mut state = self.inner.lock().expect("rate limiter lock");
        let bucket = state.buckets.entry(key.to_string()).or_insert(Bucket {
            count: 0,
            window_started: now,
        });

        if now.duration_since(bucket.window_started) >= self.window {
            bucket.count = 0;
            bucket.window_started = now;
        }

        if bucket.count >= self.max_requests {
            return false;
        }

        bucket.count += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn per_user_limits_after_configured_burst() {
        let limiter = RateLimiter::new(2, Duration::from_secs(60));

        assert!(limiter.check_user("user-1"));
        assert!(limiter.check_user("user-1"));
        assert!(!limiter.check_user("user-1"));
        assert!(limiter.check_user("user-2"));
    }

    #[test]
    fn per_ip_fallback_limits_unauthenticated_clients() {
        let limiter = RateLimiter::new(1, Duration::from_secs(60));

        assert!(limiter.check_ip("203.0.113.10"));
        assert!(!limiter.check_ip("203.0.113.10"));
        assert!(limiter.check_ip("203.0.113.11"));
    }
}
