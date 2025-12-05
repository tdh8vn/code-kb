/// Token Blacklist Service
///
/// This service manages revoked JWT tokens using Redis for fast lookups.
/// When a user logs out, their tokens are added to the blacklist until expiration.
use redis::{Client, Commands};
use crate::error::AppError;

#[derive(Clone)]
pub struct TokenBlacklistService {
    redis_client: Client,
}

impl TokenBlacklistService {
    pub fn new(redis_client: Client) -> Self {
        TokenBlacklistService { redis_client }
    }

    /// Add a token to the blacklist
    ///
    /// # Arguments
    /// * `token` - The token to blacklist (can be access or refresh token)
    /// * `ttl_seconds` - Time-to-live in seconds (until token would expire naturally)
    pub fn blacklist_token(&self, token: &str, ttl_seconds: i64) -> Result<(), AppError> {
        let mut conn = self.redis_client
            .get_connection()
            .map_err(|e| AppError::Internal(format!("Redis connection error: {}", e)))?;

        let key = format!("blacklist:{}", token);

        // Set with expiration - no need to store after token would expire anyway
        conn.set_ex::<_, _, ()>(&key, "revoked", ttl_seconds as u64)
            .map_err(|e| AppError::Internal(format!("Failed to blacklist token: {}", e)))?;

        Ok(())
    }

    /// Check if a token is blacklisted
    pub fn is_blacklisted(&self, token: &str) -> Result<bool, AppError> {
        let mut conn = self.redis_client
            .get_connection()
            .map_err(|e| AppError::Internal(format!("Redis connection error: {}", e)))?;

        let key = format!("blacklist:{}", token);

        let exists: bool = conn.exists(&key)
            .map_err(|e| AppError::Internal(format!("Failed to check blacklist: {}", e)))?;

        Ok(exists)
    }

    /// Remove a token from the blacklist (rarely needed, but available)
    pub fn remove_from_blacklist(&self, token: &str) -> Result<(), AppError> {
        let mut conn = self.redis_client
            .get_connection()
            .map_err(|e| AppError::Internal(format!("Redis connection error: {}", e)))?;

        let key = format!("blacklist:{}", token);

        conn.del::<_, ()>(&key)
            .map_err(|e| AppError::Internal(format!("Failed to remove from blacklist: {}", e)))?;

        Ok(())
    }

    /// Blacklist all tokens for a user (useful for force logout)
    /// This is a prefix-based approach - tokens should include user_id in key
    pub fn blacklist_user_tokens(&self, user_id: &str, ttl_seconds: i64) -> Result<(), AppError> {
        let mut conn = self.redis_client
            .get_connection()
            .map_err(|e| AppError::Internal(format!("Redis connection error: {}", e)))?;

        let key = format!("blacklist:user:{}", user_id);

        conn.set_ex::<_, _, ()>(&key, "revoked", ttl_seconds as u64)
            .map_err(|e| AppError::Internal(format!("Failed to blacklist user tokens: {}", e)))?;

        Ok(())
    }

    /// Check if all tokens for a user are blacklisted
    pub fn is_user_blacklisted(&self, user_id: &str) -> Result<bool, AppError> {
        let mut conn = self.redis_client
            .get_connection()
            .map_err(|e| AppError::Internal(format!("Redis connection error: {}", e)))?;

        let key = format!("blacklist:user:{}", user_id);

        let exists: bool = conn.exists(&key)
            .map_err(|e| AppError::Internal(format!("Failed to check user blacklist: {}", e)))?;

        Ok(exists)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Run only when Redis is available
    fn test_blacklist_token() {
        let redis_url = "redis://127.0.0.1:6379";
        let client = Client::open(redis_url).unwrap();
        let service = TokenBlacklistService::new(client);

        let token = "test_token_123";
        let ttl = 60; // 60 seconds

        // Blacklist the token
        let result = service.blacklist_token(token, ttl);
        assert!(result.is_ok());

        // Check if blacklisted
        let is_blacklisted = service.is_blacklisted(token).unwrap();
        assert!(is_blacklisted);

        // Remove from blacklist
        let remove_result = service.remove_from_blacklist(token);
        assert!(remove_result.is_ok());

        // Check again
        let is_blacklisted_after = service.is_blacklisted(token).unwrap();
        assert!(!is_blacklisted_after);
    }

    #[test]
    #[ignore]
    fn test_user_blacklist() {
        let redis_url = "redis://127.0.0.1:6379";
        let client = Client::open(redis_url).unwrap();
        let service = TokenBlacklistService::new(client);

        let user_id = "user_123";
        let ttl = 60;

        // Blacklist user
        let result = service.blacklist_user_tokens(user_id, ttl);
        assert!(result.is_ok());

        // Check if user is blacklisted
        let is_blacklisted = service.is_user_blacklisted(user_id).unwrap();
        assert!(is_blacklisted);
    }
}
