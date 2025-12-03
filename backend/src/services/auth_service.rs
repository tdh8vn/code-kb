/// Authentication service
///
/// This module provides authentication business logic including
/// user registration, login, and token management.

use sqlx::MySqlPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{CreateUserRequest, LoginRequest, User, UserResponse};
use crate::utils::{generate_token, hash_password, verify_password};

#[derive(Clone)]
pub struct AuthService {
    db_pool: MySqlPool,
    jwt_secret: String,
    jwt_expiration_hours: i64,
}

impl AuthService {
    pub fn new(db_pool: MySqlPool, jwt_secret: String, jwt_expiration_hours: i64) -> Self {
        AuthService {
            db_pool,
            jwt_secret,
            jwt_expiration_hours,
        }
    }

    /// Register a new user
    pub async fn register(&self, request: CreateUserRequest) -> Result<(UserResponse, String), AppError> {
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

        // Generate JWT token
        let token = generate_token(
            &user.id,
            &user.email,
            &self.jwt_secret,
            self.jwt_expiration_hours,
        )?;

        Ok((UserResponse::from(user), token))
    }

    /// Login an existing user
    pub async fn login(&self, request: LoginRequest) -> Result<(UserResponse, String), AppError> {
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

        // Generate JWT token
        let token = generate_token(
            &user.id,
            &user.email,
            &self.jwt_secret,
            self.jwt_expiration_hours,
        )?;

        Ok((UserResponse::from(user), token))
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

    /// Validate email format
    fn is_valid_email(email: &str) -> bool {
        email.contains('@') && email.contains('.') && email.len() > 3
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
