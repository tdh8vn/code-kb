/// Authentication API endpoints
///
/// This module provides HTTP endpoints for user authentication:
/// - POST /api/auth/register - User registration
/// - POST /api/auth/login - User login
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::{CreateUserRequest, LoginRequest, RefreshTokenRequest};
use crate::services::AuthService;
use crate::utils::extract_bearer_token;

// Response structures
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub user: crate::models::UserResponse,
    pub access_token: String,
    pub refresh_token: String,
}

/// POST /api/auth/register
/// Register a new user
pub async fn register(
    auth_service: web::Data<AuthService>,
    req: HttpRequest,
    request: web::Json<CreateUserRequest>,
) -> Result<impl Responder, AppError> {
    let user_agent = req
        .headers()
        .get("User-Agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    let ip_address = req
        .connection_info()
        .realip_remote_addr()
        .map(|s| s.to_string());

    let (user, access_token, refresh_token) = auth_service
        .register(request.into_inner(), user_agent, ip_address)
        .await?;

    Ok(HttpResponse::Created().json(AuthResponse { user, access_token, refresh_token }))
}

/// POST /api/auth/login
/// Login an existing user
pub async fn login(
    auth_service: web::Data<AuthService>,
    req: HttpRequest,
    request: web::Json<LoginRequest>,
) -> Result<impl Responder, AppError> {
    let user_agent = req
        .headers()
        .get("User-Agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    let ip_address = req
        .connection_info()
        .realip_remote_addr()
        .map(|s| s.to_string());

    let (user, access_token, refresh_token) = auth_service
        .login(request.into_inner(), user_agent, ip_address)
        .await?;

    Ok(HttpResponse::Ok().json(AuthResponse { user, access_token, refresh_token }))
}

/// GET /api/auth/me
/// Get current user information (requires authentication)
pub async fn get_current_user(
    auth_service: web::Data<AuthService>,
    user_id: web::ReqData<String>, // Injected by JWT middleware
) -> Result<impl Responder, AppError> {
    let user = auth_service.get_user_by_id(&user_id).await?;

    Ok(HttpResponse::Ok().json(user))
}

/// POST /api/auth/refresh
/// Refresh access token using refresh token
pub async fn refresh_token(
    auth_service: web::Data<AuthService>,
    request: web::Json<RefreshTokenRequest>,
) -> Result<impl Responder, AppError> {
    let response = auth_service.refresh_token(request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(response))
}

#[derive(Debug, Deserialize)]
pub struct LogoutRequest {
    pub refresh_token: Option<String>,
}

/// POST /api/auth/logout
/// Logout user - revoke tokens
pub async fn logout(
    auth_service: web::Data<AuthService>,
    req: HttpRequest,
    body: web::Json<LogoutRequest>,
) -> Result<impl Responder, AppError> {
    // Extract access token from Authorization header
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing authorization header".to_string()))?;

    let access_token = extract_bearer_token(auth_header)?;

    // Logout (blacklist tokens)
    auth_service
        .logout(&access_token, body.refresh_token.clone())
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "Logged out successfully"
    })))
}

/// Configure PUBLIC authentication routes (no JWT required)
/// - POST /auth/register - User registration
/// - POST /auth/login - User login
/// - POST /auth/refresh - Refresh access token
pub fn configure_auth_public(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(register))
            .route("/login", web::post().to(login))
            .route("/refresh", web::post().to(refresh_token)),
    );
}

/// Configure PROTECTED authentication routes (JWT required)
/// - GET /auth/me - Get current user
/// - POST /auth/logout - Logout user
pub fn configure_auth_protected(cfg: &mut web::ServiceConfig) {
    cfg.route("/auth/me", web::get().to(get_current_user))
        .route("/auth/logout", web::post().to(logout));
}

/// Configure authentication routes (legacy - use configure_auth_public and configure_auth_protected instead)
#[deprecated(note = "Use configure_auth_public and configure_auth_protected instead")]
pub fn configure_auth(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(register))
            .route("/login", web::post().to(login))
            .route("/me", web::get().to(get_current_user))
            .route("/refresh", web::post().to(refresh_token))
            .route("/logout", web::post().to(logout)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};
    use sqlx::MySqlPool;

    // Note: These tests require a running MySQL database
    // Run with: cargo test --test auth_api_tests -- --ignored

    async fn create_test_auth_service() -> AuthService {
        let database_url = std::env::var("TEST_DATABASE_URL")
            .unwrap_or_else(|_| "mysql://root:password@localhost:3306/graphcode_test".to_string());

        let pool = MySqlPool::connect(&database_url)
            .await
            .expect("Failed to connect to test database");

        AuthService::new(pool, "test_secret".to_string(), 24)
    }

    #[actix_web::test]
    #[ignore]
    async fn test_register_endpoint() {
        let auth_service = create_test_auth_service().await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(auth_service))
                .configure(configure_auth),
        )
        .await;

        let req = test::TestRequest::post()
            .uri("/auth/register")
            .set_json(&CreateUserRequest {
                email: "test@example.com".to_string(),
                password: "password123".to_string(),
            })
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }

    #[actix_web::test]
    #[ignore]
    async fn test_login_endpoint() {
        let auth_service = create_test_auth_service().await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(auth_service))
                .configure(configure_auth),
        )
        .await;

        // First register a user
        let register_req = test::TestRequest::post()
            .uri("/auth/register")
            .set_json(&CreateUserRequest {
                email: "login_test@example.com".to_string(),
                password: "password123".to_string(),
            })
            .to_request();

        test::call_service(&app, register_req).await;

        // Then try to login
        let login_req = test::TestRequest::post()
            .uri("/auth/login")
            .set_json(&LoginRequest {
                email: "login_test@example.com".to_string(),
                password: "password123".to_string(),
            })
            .to_request();

        let resp = test::call_service(&app, login_req).await;
        assert!(resp.status().is_success());
    }
}
