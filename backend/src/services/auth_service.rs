/// Authentication service
///
/// This module provides authentication business logic including
/// user registration, login, and token management.
use chrono::{Duration, Utc};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{CreateUserRequest, LoginRequest, RefreshToken, RefreshTokenRequest, RefreshTokenResponse, User, UserResponse};
use crate::utils::{generate_access_token, generate_refresh_token, hash_password, verify_password};
use crate::services::TokenBlacklistService;

#[derive(Clone)]
pub struct AuthService {
    db_pool: MySqlPool,
    jwt_secret: String,
    jwt_expiration_hours: i64,
    blacklist_service: Option<TokenBlacklistService>,
}

impl AuthService {
    pub fn new(db_pool: MySqlPool, jwt_secret: String, jwt_expiration_hours: i64) -> Self {
        AuthService {
            db_pool,
            jwt_secret,
            jwt_expiration_hours,
            blacklist_service: None,
        }
    }

    /// Create AuthService with token blacklist support
    pub fn with_blacklist(
        db_pool: MySqlPool,
        jwt_secret: String,
        jwt_expiration_hours: i64,
        blacklist_service: TokenBlacklistService,
    ) -> Self {
        AuthService {
            db_pool,
            jwt_secret,
            jwt_expiration_hours,
            blacklist_service: Some(blacklist_service),
        }
    }

    /// Register a new user
    pub async fn register(
        &self,
        request: CreateUserRequest,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> Result<(UserResponse, String, String), AppError> {
        // Validate email format
        if !Self::is_valid_email(&request.email) {
            return Err(AppError::BadRequest("Invalid email format".to_string()));
        }

        // Validate password strength
        if !Self::is_valid_password(&request.password) {
            return Err(AppError::BadRequest(
                "Password must be at least 8 characters long".to_string(),
            ));
        }

        // Check if user already exists
        let existing_user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE email = ?"
        )
        .bind(&request.email)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to check existing user: {}", e)))?;

        if existing_user.is_some() {
            return Err(AppError::Conflict("User with this email already exists".to_string()));
        }

        // Hash password
        let password_hash = hash_password(&request.password)?;

        // Generate user ID
        let user_id = Uuid::new_v4().to_string();

        // Insert user
        sqlx::query(
            "INSERT INTO users (id, email, password_hash) VALUES (?, ?, ?)"
        )
        .bind(&user_id)
        .bind(&request.email)
        .bind(&password_hash)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to create user: {}", e)))?;

        // Fetch created user
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = ?"
        )
        .bind(&user_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch created user: {}", e)))?;

        // Generate access token (short-lived)
        let access_token = generate_access_token(&user.id, &user.email, &self.jwt_secret)?;

        // Generate refresh token (long-lived)
        let refresh_token = self.create_refresh_token(&user.id, user_agent, ip_address).await?;

        Ok((UserResponse::from(user), access_token, refresh_token))
    }

    /// Login an existing user
    pub async fn login(
        &self,
        request: LoginRequest,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> Result<(UserResponse, String, String), AppError> {
        // Fetch user by email
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE email = ?"
        )
        .bind(&request.email)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch user: {}", e)))?;

        let user = user.ok_or_else(|| {
            AppError::Unauthorized("Invalid email or password".to_string())
        })?;

        // Verify password
        let is_valid = verify_password(&request.password, &user.password_hash)?;

        if !is_valid {
            return Err(AppError::Unauthorized(
                "Invalid email or password".to_string(),
            ));
        }

        // Generate access token (short-lived)
        let access_token = generate_access_token(&user.id, &user.email, &self.jwt_secret)?;

        // Generate refresh token (long-lived)
        let refresh_token = self.create_refresh_token(&user.id, user_agent, ip_address).await?;

        Ok((UserResponse::from(user), access_token, refresh_token))
    }

    /// Get user by ID
    pub async fn get_user_by_id(&self, user_id: &str) -> Result<UserResponse, AppError> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = ?"
        )
        .bind(user_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch user: {}", e)))?;

        user.map(UserResponse::from)
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))
    }

    /// Create and store a refresh token for a user
    async fn create_refresh_token(
        &self,
        user_id: &str,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> Result<String, AppError> {
        let token = generate_refresh_token();
        let token_hash = hash_password(&token)?; // Reuse password hashing for token
        let refresh_token_id = Uuid::new_v4().to_string();
        let expires_at = Utc::now() + Duration::days(7); // 7 days expiration

        sqlx::query(
            "INSERT INTO refresh_tokens (id, user_id, token_hash, expires_at, user_agent, ip_address)
             VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(&refresh_token_id)
        .bind(user_id)
        .bind(&token_hash)
        .bind(expires_at)
        .bind(&user_agent)
        .bind(&ip_address)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to create refresh token: {}", e)))?;

        Ok(token)
    }

    /// Refresh access token using a refresh token
    pub async fn refresh_token(&self, request: RefreshTokenRequest) -> Result<RefreshTokenResponse, AppError> {
        // Find refresh token in database
        let refresh_tokens = sqlx::query_as::<_, RefreshToken>(
            "SELECT * FROM refresh_tokens WHERE revoked = FALSE AND expires_at > NOW()"
        )
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch refresh tokens: {}", e)))?;

        // Verify the provided token matches one in the database
        let mut matched_token: Option<RefreshToken> = None;
        for token_record in refresh_tokens {
            if verify_password(&request.refresh_token, &token_record.token_hash)? {
                matched_token = Some(token_record);
                break;
            }
        }

        let token_record = matched_token
            .ok_or_else(|| AppError::Unauthorized("Invalid or expired refresh token".to_string()))?;

        // Fetch user
        let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
            .bind(&token_record.user_id)
            .fetch_one(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch user: {}", e)))?;

        // Generate new access token
        let access_token = generate_access_token(&user.id, &user.email, &self.jwt_secret)?;

        // Update last_used_at for refresh token
        sqlx::query("UPDATE refresh_tokens SET last_used_at = NOW() WHERE id = ?")
            .bind(&token_record.id)
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to update refresh token: {}", e)))?;

        // Optionally rotate refresh token (best practice)
        let new_refresh_token = self.create_refresh_token(
            &user.id,
            token_record.user_agent.clone(),
            token_record.ip_address.clone(),
        ).await?;

        // Revoke old refresh token
        sqlx::query("UPDATE refresh_tokens SET revoked = TRUE, revoked_at = NOW() WHERE id = ?")
            .bind(&token_record.id)
            .execute(&self.db_pool)
            .await
            .ok(); // Ignore errors here

        Ok(RefreshTokenResponse {
            access_token,
            refresh_token: new_refresh_token,
        })
    }

    /// Logout user - revoke refresh token and blacklist access token
    pub async fn logout(&self, access_token: &str, refresh_token: Option<String>) -> Result<(), AppError> {
        // Blacklist the access token if blacklist service is available
        if let Some(ref blacklist) = self.blacklist_service {
            // Access tokens expire in 15 minutes (900 seconds)
            blacklist.blacklist_token(access_token, 900)?;
        }

        // Revoke refresh token if provided
        if let Some(rt) = refresh_token {
            // Find and revoke the refresh token
            let refresh_tokens = sqlx::query_as::<_, RefreshToken>(
                "SELECT * FROM refresh_tokens WHERE revoked = FALSE"
            )
            .fetch_all(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to fetch refresh tokens: {}", e)))?;

            for token_record in refresh_tokens {
                if verify_password(&rt, &token_record.token_hash).unwrap_or(false) {
                    sqlx::query("UPDATE refresh_tokens SET revoked = TRUE, revoked_at = NOW() WHERE id = ?")
                        .bind(&token_record.id)
                        .execute(&self.db_pool)
                        .await
                        .ok();
                    break;
                }
            }
        }

        Ok(())
    }

    /// Check if an access token is blacklisted
    pub fn is_token_blacklisted(&self, token: &str) -> Result<bool, AppError> {
        if let Some(ref blacklist) = self.blacklist_service {
            blacklist.is_blacklisted(token)
        } else {
            Ok(false) // No blacklist service, token is not blacklisted
        }
    }

    /// Validate email format
    fn is_valid_email(email: &str) -> bool {
        if email.len() <= 3 || !email.contains('@') || !email.contains('.') {
            return false;
        }

        // Check that there's at least one character before '@'
        let parts: Vec<&str> = email.split('@').collect();
        if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
            return false;
        }

        // Check that domain has at least one character before '.'
        let domain_parts: Vec<&str> = parts[1].split('.').collect();
        domain_parts.iter().all(|part| !part.is_empty())
    }

    /// Validate password strength
    fn is_valid_password(password: &str) -> bool {
        password.len() >= 8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_valid_email() {
        assert!(AuthService::is_valid_email("test@example.com"));
        assert!(AuthService::is_valid_email("user.name@domain.co.uk"));
        assert!(!AuthService::is_valid_email("invalid"));
        assert!(!AuthService::is_valid_email("@example.com"));
        assert!(!AuthService::is_valid_email("test@"));
    }

    #[test]
    fn test_is_valid_password() {
        assert!(AuthService::is_valid_password("password123"));
        assert!(AuthService::is_valid_password("12345678"));
        assert!(!AuthService::is_valid_password("short"));
        assert!(!AuthService::is_valid_password("1234567"));
    }
}
