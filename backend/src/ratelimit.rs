use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::error::AppError;

/// Small fixed-window limiter for credential endpoints. In-process is deliberate:
/// it is a abuse roadblock, not the source of truth for account security
/// (Argon2 + PIN lockout and OTP attempt counters live in Postgres).
pub struct RateLimiter {
    window: Duration,
    max: u32,
    buckets: Mutex<HashMap<String, (u32, Instant)>>,
}

impl RateLimiter {
    pub fn new(window: Duration, max: u32) -> Self {
        Self { window, max, buckets: Mutex::new(HashMap::new()) }
    }

    pub fn check(&self, key: impl Into<String>) -> Result<(), AppError> {
        let key = key.into();
        let now = Instant::now();
        let mut buckets = self.buckets.lock().expect("rate limiter poisoned");
        if buckets.len() > 20_000 {
            buckets.retain(|_, (_, started)| now.duration_since(*started) < self.window);
        }
        let entry = buckets.entry(key).or_insert((0, now));
        if now.duration_since(entry.1) >= self.window {
            *entry = (1, now);
            return Ok(());
        }
        if entry.0 >= self.max {
            let remaining = self.window.saturating_sub(now.duration_since(entry.1));
            return Err(AppError::RateLimited(remaining.as_secs().max(1)));
        }
        entry.0 += 1;
        Ok(())
    }
}

pub struct Limiters {
    pub login: RateLimiter,
    pub register: RateLimiter,
    pub otp: RateLimiter,
    pub pin: RateLimiter,
    pub money: RateLimiter,
    pub lookup: RateLimiter,
}

impl Limiters {
    pub fn new() -> Self {
        Self {
            login: RateLimiter::new(Duration::from_secs(300), 10),
            register: RateLimiter::new(Duration::from_secs(3600), 5),
            otp: RateLimiter::new(Duration::from_secs(600), 5),
            pin: RateLimiter::new(Duration::from_secs(300), 8),
            money: RateLimiter::new(Duration::from_secs(60), 12),
            lookup: RateLimiter::new(Duration::from_secs(60), 40),
        }
    }
}
