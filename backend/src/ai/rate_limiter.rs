//! Rate limiting and retry logic for LLM providers (P5-004)
//!
//! Provides:
//! - Token bucket rate limiting (requests per minute, tokens per minute)
//! - Exponential backoff with jitter for retries
//! - Wraps any LLMProvider with rate limiting capabilities

use async_trait::async_trait;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use tokio::time::sleep;

use crate::error::AppError;
use super::{ChatMessage, LLMConfig, LLMProvider, LLMResponse, RateLimitConfig};

/// Token bucket for rate limiting
struct TokenBucket {
    /// Maximum tokens (capacity)
    capacity: u32,
    /// Current available tokens
    tokens: AtomicU32,
    /// Tokens refilled per second
    refill_rate: f64,
    /// Last refill time
    last_refill: Mutex<Instant>,
}

impl TokenBucket {
    fn new(capacity: u32, refill_per_minute: u32) -> Self {
        TokenBucket {
            capacity,
            tokens: AtomicU32::new(capacity),
            refill_rate: refill_per_minute as f64 / 60.0,
            last_refill: Mutex::new(Instant::now()),
        }
    }

    async fn try_acquire(&self, count: u32) -> bool {
        // Refill tokens based on elapsed time
        let mut last_refill = self.last_refill.lock().await;
        let now = Instant::now();
        let elapsed = now.duration_since(*last_refill).as_secs_f64();
        let refill_tokens = (elapsed * self.refill_rate) as u32;

        if refill_tokens > 0 {
            let current = self.tokens.load(Ordering::SeqCst);
            let new_tokens = std::cmp::min(current + refill_tokens, self.capacity);
            self.tokens.store(new_tokens, Ordering::SeqCst);
            *last_refill = now;
        }

        // Try to acquire tokens
        loop {
            let current = self.tokens.load(Ordering::SeqCst);
            if current < count {
                return false;
            }
            if self
                .tokens
                .compare_exchange(current, current - count, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                return true;
            }
        }
    }

    async fn wait_and_acquire(&self, count: u32, timeout: Duration) -> Result<(), AppError> {
        let start = Instant::now();
        let check_interval = Duration::from_millis(100);

        while start.elapsed() < timeout {
            if self.try_acquire(count).await {
                return Ok(());
            }
            sleep(check_interval).await;
        }

        Err(AppError::InternalError(
            "Rate limit timeout: could not acquire tokens".to_string(),
        ))
    }
}

/// Rate-limited LLM provider wrapper
pub struct RateLimitedProvider {
    /// The underlying LLM provider
    inner: Arc<dyn LLMProvider>,
    /// Request rate limiter
    request_limiter: TokenBucket,
    /// Token rate limiter (for API token limits)
    token_limiter: TokenBucket,
    /// Configuration
    config: RateLimitConfig,
}

impl RateLimitedProvider {
    /// Create a new rate-limited provider
    pub fn new(inner: Arc<dyn LLMProvider>, config: RateLimitConfig) -> Self {
        RateLimitedProvider {
            inner,
            request_limiter: TokenBucket::new(
                config.requests_per_minute,
                config.requests_per_minute,
            ),
            token_limiter: TokenBucket::new(
                config.tokens_per_minute,
                config.tokens_per_minute,
            ),
            config,
        }
    }

    /// Create with default rate limits
    pub fn with_defaults(inner: Arc<dyn LLMProvider>) -> Self {
        Self::new(inner, RateLimitConfig::default())
    }

    /// Calculate exponential backoff delay with jitter
    fn calculate_backoff(&self, attempt: u32) -> Duration {
        let base_delay = self.config.retry_delay.as_millis() as f64;
        let exponential_delay = base_delay * (2.0_f64.powi(attempt as i32));

        // Add jitter (±25%)
        let jitter = (rand_jitter() - 0.5) * 0.5 * exponential_delay;
        let final_delay = exponential_delay + jitter;

        // Cap at 60 seconds
        let capped_delay = final_delay.min(60_000.0);
        Duration::from_millis(capped_delay as u64)
    }

    /// Check if error is retryable
    fn is_retryable_error(&self, error: &AppError) -> bool {
        match error {
            AppError::InternalError(msg) => {
                // Retry on rate limit or transient errors
                msg.contains("429") // Rate limit
                    || msg.contains("rate limit")
                    || msg.contains("Rate limit")
                    || msg.contains("503") // Service unavailable
                    || msg.contains("502") // Bad gateway
                    || msg.contains("timeout")
                    || msg.contains("Timeout")
                    || msg.contains("connection")
            }
            _ => false,
        }
    }

    /// Execute with retry logic
    async fn execute_with_retry<F, Fut>(&self, operation: F) -> Result<LLMResponse, AppError>
    where
        F: Fn() -> Fut,
        Fut: std::future::Future<Output = Result<LLMResponse, AppError>>,
    {
        let mut last_error = None;

        for attempt in 0..=self.config.max_retries {
            // Wait for rate limit token
            self.request_limiter
                .wait_and_acquire(1, Duration::from_secs(30))
                .await?;

            match operation().await {
                Ok(response) => {
                    // Update token usage for rate limiting
                    if let Some(usage) = &response.usage {
                        // Try to consume tokens, but don't fail if we can't
                        let _ = self.token_limiter.try_acquire(usage.total_tokens).await;
                    }
                    return Ok(response);
                }
                Err(e) => {
                    log::warn!(
                        "LLM request failed (attempt {}/{}): {}",
                        attempt + 1,
                        self.config.max_retries + 1,
                        e
                    );

                    if !self.is_retryable_error(&e) || attempt == self.config.max_retries {
                        return Err(e);
                    }

                    last_error = Some(e);
                    let backoff = self.calculate_backoff(attempt);
                    log::info!("Retrying in {:?}...", backoff);
                    sleep(backoff).await;
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            AppError::InternalError("Unknown error during retry".to_string())
        }))
    }
}

/// Simple random jitter (0.0 to 1.0)
fn rand_jitter() -> f64 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    let state = RandomState::new();
    let mut hasher = state.build_hasher();
    hasher.write_u64(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64);
    (hasher.finish() % 1000) as f64 / 1000.0
}

#[async_trait]
impl LLMProvider for RateLimitedProvider {
    fn name(&self) -> &str {
        self.inner.name()
    }

    async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        config: Option<LLMConfig>,
    ) -> Result<LLMResponse, AppError> {
        let inner = self.inner.clone();
        let messages = messages.clone();
        let config = config.clone();

        self.execute_with_retry(|| {
            let inner = inner.clone();
            let messages = messages.clone();
            let config = config.clone();
            async move { inner.chat(messages, config).await }
        })
        .await
    }
}

/// Builder for RateLimitedProvider
pub struct RateLimitedProviderBuilder {
    inner: Arc<dyn LLMProvider>,
    requests_per_minute: u32,
    tokens_per_minute: u32,
    retry_delay: Duration,
    max_retries: u32,
}

impl RateLimitedProviderBuilder {
    pub fn new(inner: Arc<dyn LLMProvider>) -> Self {
        let defaults = RateLimitConfig::default();
        RateLimitedProviderBuilder {
            inner,
            requests_per_minute: defaults.requests_per_minute,
            tokens_per_minute: defaults.tokens_per_minute,
            retry_delay: defaults.retry_delay,
            max_retries: defaults.max_retries,
        }
    }

    pub fn requests_per_minute(mut self, rpm: u32) -> Self {
        self.requests_per_minute = rpm;
        self
    }

    pub fn tokens_per_minute(mut self, tpm: u32) -> Self {
        self.tokens_per_minute = tpm;
        self
    }

    pub fn retry_delay(mut self, delay: Duration) -> Self {
        self.retry_delay = delay;
        self
    }

    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    pub fn build(self) -> RateLimitedProvider {
        RateLimitedProvider::new(
            self.inner,
            RateLimitConfig {
                requests_per_minute: self.requests_per_minute,
                tokens_per_minute: self.tokens_per_minute,
                retry_delay: self.retry_delay,
                max_retries: self.max_retries,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backoff_calculation() {
        let config = RateLimitConfig {
            requests_per_minute: 60,
            tokens_per_minute: 100_000,
            retry_delay: Duration::from_secs(1),
            max_retries: 3,
        };

        // Create a mock provider for testing
        struct MockProvider;

        #[async_trait]
        impl LLMProvider for MockProvider {
            fn name(&self) -> &str { "mock" }
            async fn chat(&self, _: Vec<ChatMessage>, _: Option<LLMConfig>) -> Result<LLMResponse, AppError> {
                Ok(LLMResponse {
                    content: "test".to_string(),
                    usage: None,
                    model: "test".to_string(),
                    finish_reason: None,
                })
            }
        }

        let provider = RateLimitedProvider::new(Arc::new(MockProvider), config);

        // Test exponential growth
        let delay0 = provider.calculate_backoff(0);
        let delay1 = provider.calculate_backoff(1);
        let delay2 = provider.calculate_backoff(2);

        // delay1 should be roughly 2x delay0 (with jitter)
        assert!(delay1 > delay0);
        assert!(delay2 > delay1);

        // Should be capped at 60 seconds
        let delay_high = provider.calculate_backoff(10);
        assert!(delay_high <= Duration::from_secs(61));
    }

    #[test]
    fn test_retryable_error_detection() {
        struct MockProvider;

        #[async_trait]
        impl LLMProvider for MockProvider {
            fn name(&self) -> &str { "mock" }
            async fn chat(&self, _: Vec<ChatMessage>, _: Option<LLMConfig>) -> Result<LLMResponse, AppError> {
                Ok(LLMResponse {
                    content: "test".to_string(),
                    usage: None,
                    model: "test".to_string(),
                    finish_reason: None,
                })
            }
        }

        let provider = RateLimitedProvider::with_defaults(Arc::new(MockProvider));

        // Rate limit errors should be retryable
        assert!(provider.is_retryable_error(&AppError::InternalError("429 Too Many Requests".to_string())));
        assert!(provider.is_retryable_error(&AppError::InternalError("rate limit exceeded".to_string())));
        assert!(provider.is_retryable_error(&AppError::InternalError("503 Service Unavailable".to_string())));
        assert!(provider.is_retryable_error(&AppError::InternalError("connection timeout".to_string())));

        // Other errors should not be retryable
        assert!(!provider.is_retryable_error(&AppError::InternalError("Invalid API key".to_string())));
        assert!(!provider.is_retryable_error(&AppError::InternalError("400 Bad Request".to_string())));
    }

    #[tokio::test]
    async fn test_token_bucket() {
        let bucket = TokenBucket::new(10, 60); // 10 capacity, 1 per second refill

        // Should be able to acquire initially
        assert!(bucket.try_acquire(5).await);
        assert!(bucket.try_acquire(5).await);

        // Should fail when empty
        assert!(!bucket.try_acquire(1).await);
    }
}
