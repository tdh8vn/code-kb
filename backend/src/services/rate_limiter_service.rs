/// Rate Limiter Service
///
/// This service implements rate limiting using Redis with sliding window algorithm.
/// Prevents API abuse by limiting the number of requests per time window.

use redis::{Client, Commands, RedisError};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::AppError;

#[derive(Clone)]
pub struct RateLimiterService {
    redis_client: Client,
}

#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    /// Maximum number of requests allowed in the window
    pub max_requests: usize,
    /// Time window in seconds
    pub window_seconds: u64,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        RateLimitConfig {
            max_requests: 100,
            window_seconds: 60, // 100 requests per minute
        }
    }
}

impl RateLimiterService {
    pub fn new(redis_client: Client) -> Self {
        RateLimiterService { redis_client }
    }

    /// Check if a request is allowed under rate limit
    ///
    /// Returns (is_allowed, remaining_requests, reset_time)
    pub fn check_rate_limit(
        &self,
        key: &str,
        config: &RateLimitConfig,
    ) -> Result<(bool, usize, u64), AppError> {
        let mut conn = self
            .redis_client
            .get_connection()
            .map_err(|e| AppError::Internal(format!("Redis connection error: {}", e)))?;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let window_start = now - config.window_seconds;
        let redis_key = format!("ratelimit:{}", key);

        // Sliding window algorithm using sorted set
        // 1. Remove old entries outside the window
        let _: Result<(), RedisError> = redis::cmd("ZREMRANGEBYSCORE")
            .arg(&redis_key)
            .arg("-inf")
            .arg(window_start)
            .query(&mut conn);

        // 2. Count current requests in window
        let current_count: usize = conn
            .zcard(&redis_key)
            .map_err(|e| AppError::Internal(format!("Failed to count requests: {}", e)))?;

        // 3. Check if limit exceeded
        if current_count >= config.max_requests {
            // Get the oldest request timestamp to calculate reset time
            let oldest: Vec<(String, f64)> = conn
                .zrange_withscores(&redis_key, 0, 0)
                .unwrap_or_default();

            let reset_time = if let Some((_, score)) = oldest.first() {
                (*score as u64) + config.window_seconds
            } else {
                now + config.window_seconds
            };

            return Ok((false, 0, reset_time));
        }

        // 4. Add current request
        let _: Result<(), RedisError> = redis::cmd("ZADD")
            .arg(&redis_key)
            .arg(now)
            .arg(format!("{}:{}", now, uuid::Uuid::new_v4()))
            .query(&mut conn);

        // 5. Set expiration on the key
        let _: Result<(), RedisError> = conn.expire(&redis_key, (config.window_seconds * 2) as i64);

        let remaining = config.max_requests - current_count - 1;
        let reset_time = now + config.window_seconds;

        Ok((true, remaining, reset_time))
    }

    /// Check rate limit for a user (by user_id)
    pub fn check_user_rate_limit(
        &self,
        user_id: &str,
        config: &RateLimitConfig,
    ) -> Result<(bool, usize, u64), AppError> {
        let key = format!("user:{}", user_id);
        self.check_rate_limit(&key, config)
    }

    /// Check rate limit for an IP address
    pub fn check_ip_rate_limit(
        &self,
        ip: &str,
        config: &RateLimitConfig,
    ) -> Result<(bool, usize, u64), AppError> {
        let key = format!("ip:{}", ip);
        self.check_rate_limit(&key, config)
    }

    /// Reset rate limit for a specific key
    pub fn reset_rate_limit(&self, key: &str) -> Result<(), AppError> {
        let mut conn = self
            .redis_client
            .get_connection()
            .map_err(|e| AppError::Internal(format!("Redis connection error: {}", e)))?;

        let redis_key = format!("ratelimit:{}", key);
        conn.del::<_, ()>(&redis_key)
            .map_err(|e| AppError::Internal(format!("Failed to reset rate limit: {}", e)))?;

        Ok(())
    }
}

/// Predefined rate limit configurations
pub mod configs {
    use super::RateLimitConfig;

    /// Strict: 30 requests per minute (login, register)
    pub fn strict() -> RateLimitConfig {
        RateLimitConfig {
            max_requests: 30,
            window_seconds: 60,
        }
    }

    /// Standard: 100 requests per minute (general API)
    pub fn standard() -> RateLimitConfig {
        RateLimitConfig {
            max_requests: 100,
            window_seconds: 60,
        }
    }

    /// Relaxed: 500 requests per minute (read-only operations)
    pub fn relaxed() -> RateLimitConfig {
        RateLimitConfig {
            max_requests: 500,
            window_seconds: 60,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Run only when Redis is available
    fn test_rate_limit() {
        let redis_url = "redis://127.0.0.1:6379";
        let client = Client::open(redis_url).unwrap();
        let service = RateLimiterService::new(client);

        let config = RateLimitConfig {
            max_requests: 5,
            window_seconds: 60,
        };

        // First 5 requests should be allowed
        for i in 0..5 {
            let (allowed, remaining, _) = service
                .check_rate_limit("test_user", &config)
                .unwrap();
            assert!(allowed, "Request {} should be allowed", i + 1);
            assert_eq!(remaining, 4 - i);
        }

        // 6th request should be denied
        let (allowed, remaining, _) = service
            .check_rate_limit("test_user", &config)
            .unwrap();
        assert!(!allowed, "Request 6 should be denied");
        assert_eq!(remaining, 0);

        // Reset and try again
        service.reset_rate_limit("test_user").unwrap();
        let (allowed, _, _) = service
            .check_rate_limit("test_user", &config)
            .unwrap();
        assert!(allowed, "After reset, request should be allowed");
    }
}
