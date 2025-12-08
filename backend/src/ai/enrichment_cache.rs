//! Enrichment Cache Service (P5-009)
//!
//! Provides Redis-based caching for enrichment results:
//! - Content-hash based keys (cache invalidates when code changes)
//! - 1-week TTL (configurable)
//! - 90% cache hit target for cost optimization
//!
//! Key format: `enrich:{project_id}:{entity_type}:{content_hash}`

use redis::AsyncCommands;
use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use std::time::Duration;

use crate::error::AppError;

/// Default TTL: 7 days
const DEFAULT_TTL_SECONDS: u64 = 7 * 24 * 60 * 60;

/// Cache key prefix
const CACHE_PREFIX: &str = "enrich";

/// Enrichment cache service
#[derive(Clone)]
pub struct EnrichmentCache {
    redis_pool: redis::aio::ConnectionManager,
    ttl_seconds: u64,
}

impl EnrichmentCache {
    /// Create a new enrichment cache
    pub fn new(redis_pool: redis::aio::ConnectionManager) -> Self {
        EnrichmentCache {
            redis_pool,
            ttl_seconds: DEFAULT_TTL_SECONDS,
        }
    }

    /// Create with custom TTL
    pub fn with_ttl(redis_pool: redis::aio::ConnectionManager, ttl: Duration) -> Self {
        EnrichmentCache {
            redis_pool,
            ttl_seconds: ttl.as_secs(),
        }
    }

    /// Generate cache key from content hash
    fn generate_key(
        &self,
        project_id: &str,
        entity_type: &str,
        qualified_name: &str,
        content_hash: &str,
    ) -> String {
        format!(
            "{}:{}:{}:{}:{}",
            CACHE_PREFIX, project_id, entity_type, qualified_name, content_hash
        )
    }

    /// Compute SHA256 hash of source code
    pub fn hash_content(source_code: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(source_code.as_bytes());
        let result = hasher.finalize();
        format!("{:x}", result)
    }

    /// Get cached enrichment result
    pub async fn get<T: DeserializeOwned>(
        &self,
        project_id: &str,
        entity_type: &str,
        qualified_name: &str,
        source_code: &str,
    ) -> Result<Option<CachedEnrichment<T>>, AppError> {
        let content_hash = Self::hash_content(source_code);
        let key = self.generate_key(project_id, entity_type, qualified_name, &content_hash);

        let mut conn = self.redis_pool.clone();
        let result: Option<String> = conn
            .get(&key)
            .await
            .map_err(|e| AppError::InternalError(format!("Redis get error: {}", e)))?;

        match result {
            Some(json) => {
                let cached: CachedEnrichment<T> = serde_json::from_str(&json).map_err(|e| {
                    AppError::InternalError(format!("Cache deserialize error: {}", e))
                })?;
                Ok(Some(cached))
            }
            None => Ok(None),
        }
    }

    /// Store enrichment result in cache
    pub async fn set<T: Serialize>(
        &self,
        project_id: &str,
        entity_type: &str,
        qualified_name: &str,
        source_code: &str,
        enrichment: &T,
        tokens_used: Option<u32>,
    ) -> Result<(), AppError> {
        let content_hash = Self::hash_content(source_code);
        let key = self.generate_key(project_id, entity_type, qualified_name, &content_hash);

        let cached = CachedEnrichment {
            data: enrichment,
            content_hash: content_hash.clone(),
            cached_at: chrono::Utc::now().timestamp(),
            tokens_used,
        };

        let json = serde_json::to_string(&cached)
            .map_err(|e| AppError::InternalError(format!("Cache serialize error: {}", e)))?;

        let mut conn = self.redis_pool.clone();
        conn.set_ex(&key, &json, self.ttl_seconds)
            .await
            .map_err(|e| AppError::InternalError(format!("Redis set error: {}", e)))?;

        Ok(())
    }

    /// Invalidate cache for a specific entity
    pub async fn invalidate(
        &self,
        project_id: &str,
        entity_type: &str,
        qualified_name: &str,
    ) -> Result<u64, AppError> {
        let pattern = format!(
            "{}:{}:{}:{}:*",
            CACHE_PREFIX, project_id, entity_type, qualified_name
        );

        let mut conn = self.redis_pool.clone();

        // Use SCAN to find matching keys
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::InternalError(format!("Redis KEYS error: {}", e)))?;

        if keys.is_empty() {
            return Ok(0);
        }

        // Delete all matching keys
        let deleted: u64 = conn
            .del(&keys)
            .await
            .map_err(|e| AppError::InternalError(format!("Redis DEL error: {}", e)))?;

        Ok(deleted)
    }

    /// Invalidate all cache for a project
    pub async fn invalidate_project(&self, project_id: &str) -> Result<u64, AppError> {
        let pattern = format!("{}:{}:*", CACHE_PREFIX, project_id);

        let mut conn = self.redis_pool.clone();

        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::InternalError(format!("Redis KEYS error: {}", e)))?;

        if keys.is_empty() {
            return Ok(0);
        }

        let deleted: u64 = conn
            .del(&keys)
            .await
            .map_err(|e| AppError::InternalError(format!("Redis DEL error: {}", e)))?;

        Ok(deleted)
    }

    /// Get cache statistics for a project
    pub async fn get_stats(&self, project_id: &str) -> Result<CacheStats, AppError> {
        let pattern = format!("{}:{}:*", CACHE_PREFIX, project_id);

        let mut conn = self.redis_pool.clone();

        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::InternalError(format!("Redis KEYS error: {}", e)))?;

        let mut total_size: usize = 0;
        let mut class_count = 0;
        let mut method_count = 0;
        let mut module_count = 0;

        for key in &keys {
            let size: usize = conn
                .strlen(key)
                .await
                .map_err(|e| AppError::InternalError(format!("Redis STRLEN error: {}", e)))?;
            total_size += size;

            // Count by entity type
            if key.contains(":Class:") {
                class_count += 1;
            } else if key.contains(":Method:") || key.contains(":Function:") {
                method_count += 1;
            } else if key.contains(":Module:") {
                module_count += 1;
            }
        }

        Ok(CacheStats {
            total_entries: keys.len(),
            total_size_bytes: total_size,
            class_count,
            method_count,
            module_count,
        })
    }
}

/// Cached enrichment wrapper with metadata
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CachedEnrichment<T> {
    /// The cached enrichment data
    pub data: T,
    /// Hash of the source code when cached
    pub content_hash: String,
    /// Unix timestamp when cached
    pub cached_at: i64,
    /// Tokens used for this enrichment (for cost tracking)
    pub tokens_used: Option<u32>,
}

/// Cache statistics
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CacheStats {
    /// Total number of cached entries
    pub total_entries: usize,
    /// Total size in bytes
    pub total_size_bytes: usize,
    /// Number of cached classes
    pub class_count: usize,
    /// Number of cached methods
    pub method_count: usize,
    /// Number of cached modules
    pub module_count: usize,
}

/// Cache hit/miss tracker for monitoring
#[derive(Debug, Default)]
pub struct CacheMetrics {
    hits: std::sync::atomic::AtomicU64,
    misses: std::sync::atomic::AtomicU64,
}

impl CacheMetrics {
    pub fn new() -> Self {
        CacheMetrics::default()
    }

    pub fn record_hit(&self) {
        self.hits
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn record_miss(&self) {
        self.misses
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn get_stats(&self) -> (u64, u64, f64) {
        let hits = self.hits.load(std::sync::atomic::Ordering::Relaxed);
        let misses = self.misses.load(std::sync::atomic::Ordering::Relaxed);
        let total = hits + misses;
        let hit_rate = if total > 0 {
            hits as f64 / total as f64
        } else {
            0.0
        };
        (hits, misses, hit_rate)
    }

    pub fn reset(&self) {
        self.hits.store(0, std::sync::atomic::Ordering::Relaxed);
        self.misses.store(0, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_content() {
        let hash1 = EnrichmentCache::hash_content("class Foo {}");
        let hash2 = EnrichmentCache::hash_content("class Foo {}");
        let hash3 = EnrichmentCache::hash_content("class Bar {}");

        // Same content = same hash
        assert_eq!(hash1, hash2);

        // Different content = different hash
        assert_ne!(hash1, hash3);

        // Hash is 64 hex characters (SHA256)
        assert_eq!(hash1.len(), 64);
    }

    #[test]
    fn test_cache_metrics() {
        let metrics = CacheMetrics::new();

        metrics.record_hit();
        metrics.record_hit();
        metrics.record_miss();

        let (hits, misses, rate) = metrics.get_stats();
        assert_eq!(hits, 2);
        assert_eq!(misses, 1);
        assert!((rate - 0.666).abs() < 0.01); // ~66.6% hit rate

        metrics.reset();
        let (hits, misses, _) = metrics.get_stats();
        assert_eq!(hits, 0);
        assert_eq!(misses, 0);
    }
}
