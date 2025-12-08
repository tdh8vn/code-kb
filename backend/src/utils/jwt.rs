/// JWT token generation and validation
///
/// This module provides JSON Web Token (JWT) generation and validation
/// for user authentication.

use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

/// JWT Claims structure
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,  // Subject (user ID)
    pub email: String, // User email
    pub exp: i64,     // Expiration time (Unix timestamp)
    pub iat: i64,     // Issued at (Unix timestamp)
}

/// Generate a JWT token for a user
pub fn generate_token(
    user_id: &str,
    email: &str,
    secret: &str,
    expiration_hours: i64,
) -> Result<String, AppError> {
    let now = Utc::now();
    let expiration = now + Duration::hours(expiration_hours);

    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        exp: expiration.timestamp(),
        iat: now.timestamp(),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate token: {}", e)))
}

/// Validate a JWT token and extract claims
pub fn validate_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|e| AppError::Unauthorized(format!("Invalid token: {}", e)))
}

/// Extract token from Authorization header (Bearer token)
pub fn extract_bearer_token(auth_header: &str) -> Result<String, AppError> {
    if !auth_header.starts_with("Bearer ") {
        return Err(AppError::Unauthorized(
            "Invalid authorization header format".to_string(),
        ));
    }

    Ok(auth_header[7..].to_string())
}

/// Access token expiration in minutes
const ACCESS_TOKEN_EXPIRATION_MINUTES: i64 = 15;

/// Generate an access token (short-lived, for API requests)
pub fn generate_access_token(
    user_id: &str,
    email: &str,
    secret: &str,
) -> Result<String, AppError> {
    let now = Utc::now();
    let expiration = now + Duration::minutes(ACCESS_TOKEN_EXPIRATION_MINUTES);

    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        exp: expiration.timestamp(),
        iat: now.timestamp(),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate access token: {}", e)))
}

/// Generate a refresh token (long-lived, secure random string)
pub fn generate_refresh_token() -> String {
    // Generate a secure random UUID-based token
    format!("{}{}", Uuid::new_v4(), Uuid::new_v4()).replace("-", "")
}

/// Token types for blacklist
#[derive(Debug, Clone, Copy)]
pub enum TokenType {
    Access,
    Refresh,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_validate_token() {
        let user_id = "123e4567-e89b-12d3-a456-426614174000";
        let email = "test@example.com";
        let secret = "test_secret_key";
        let expiration_hours = 24;

        // Generate token
        let token_result = generate_token(user_id, email, secret, expiration_hours);
        assert!(token_result.is_ok());
        let token = token_result.unwrap();
        assert!(!token.is_empty());

        // Validate token
        let claims_result = validate_token(&token, secret);
        assert!(claims_result.is_ok());
        let claims = claims_result.unwrap();

        assert_eq!(claims.sub, user_id);
        assert_eq!(claims.email, email);
    }

    #[test]
    fn test_validate_token_with_wrong_secret() {
        let user_id = "123e4567-e89b-12d3-a456-426614174000";
        let email = "test@example.com";
        let secret = "test_secret_key";
        let wrong_secret = "wrong_secret_key";

        let token = generate_token(user_id, email, secret, 24).unwrap();

        let claims_result = validate_token(&token, wrong_secret);
        assert!(claims_result.is_err());
    }

    #[test]
    fn test_extract_bearer_token() {
        let auth_header = "Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9";
        let token_result = extract_bearer_token(auth_header);

        assert!(token_result.is_ok());
        assert_eq!(
            token_result.unwrap(),
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9"
        );
    }

    #[test]
    fn test_extract_bearer_token_invalid_format() {
        let auth_header = "InvalidFormat token_here";
        let token_result = extract_bearer_token(auth_header);

        assert!(token_result.is_err());
    }

    #[test]
    fn test_expired_token() {
        let user_id = "123e4567-e89b-12d3-a456-426614174000";
        let email = "test@example.com";
        let secret = "test_secret_key";

        // Create token with negative expiration (already expired)
        let claims = Claims {
            sub: user_id.to_string(),
            email: email.to_string(),
            exp: (Utc::now() - Duration::hours(1)).timestamp(),
            iat: Utc::now().timestamp(),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .unwrap();

        // Validation should fail for expired token
        let validate_result = validate_token(&token, secret);
        assert!(validate_result.is_err());
    }
}
