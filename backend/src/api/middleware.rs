/// API middleware
///
/// This module provides middleware for JWT authentication
/// and other cross-cutting concerns.
use actix_web::{
    body::EitherBody,
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage, HttpResponse,
};
use futures_util::future::LocalBoxFuture;
use std::future::{ready, Ready};
use std::rc::Rc;

use crate::utils::{extract_bearer_token, validate_token};

/// JWT Authentication Middleware
pub struct JwtAuth {
    jwt_secret: String,
}

impl JwtAuth {
    pub fn new(jwt_secret: String) -> Self {
        JwtAuth { jwt_secret }
    }
}

impl<S, B> Transform<S, ServiceRequest> for JwtAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = JwtAuthMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(JwtAuthMiddleware {
            service: Rc::new(service),
            jwt_secret: self.jwt_secret.clone(),
        }))
    }
}

pub struct JwtAuthMiddleware<S> {
    service: Rc<S>,
    jwt_secret: String,
}

impl<S, B> Service<ServiceRequest> for JwtAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = Rc::clone(&self.service);
        let jwt_secret = self.jwt_secret.clone();

        Box::pin(async move {
            // Skip JWT validation for OPTIONS preflight requests (CORS)
            if req.method() == actix_web::http::Method::OPTIONS {
                return service.call(req).await.map(|res| res.map_into_left_body());
            }

            // Get Authorization header
            let auth_header = req
                .headers()
                .get("Authorization")
                .and_then(|h| h.to_str().ok());

            if let Some(auth_header) = auth_header {
                // Extract token from Bearer header
                match extract_bearer_token(auth_header) {
                    Ok(token) => {
                        // Validate token and extract claims
                        match validate_token(&token, &jwt_secret) {
                            Ok(claims) => {
                                // Insert user_id into request extensions for use in handlers
                                req.extensions_mut().insert(claims.sub.clone());
                                service.call(req).await.map(|res| res.map_into_left_body())
                            }
                            Err(_) => {
                                // Return 401 as a proper response (goes through CORS middleware)
                                let response = HttpResponse::Unauthorized()
                                    .json(serde_json::json!({"error": "Invalid token"}));
                                Ok(req.into_response(response).map_into_right_body())
                            }
                        }
                    }
                    Err(_) => {
                        let response = HttpResponse::Unauthorized()
                            .json(serde_json::json!({"error": "Invalid authorization header"}));
                        Ok(req.into_response(response).map_into_right_body())
                    }
                }
            } else {
                let response = HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Missing authorization header"}));
                Ok(req.into_response(response).map_into_right_body())
            }
        })
    }
}

/// Extract user ID from request (after JWT middleware)
pub fn extract_user_id(req: &ServiceRequest) -> Option<String> {
    req.extensions().get::<String>().cloned()
}

// ============================================================================
// RATE LIMITING MIDDLEWARE
// ============================================================================

use actix_web::error::ErrorTooManyRequests;
use crate::services::{RateLimiterService, RateLimitConfig, ProjectTokenService};

// ============================================================================
// PROJECT TOKEN AUTHENTICATION MIDDLEWARE (for MCP API)
// ============================================================================

/// Project Token Authentication Middleware
///
/// This middleware validates project tokens (pkt_xxx format) for MCP API access.
/// It extracts the token from the Authorization header, validates it,
/// and inserts the project_id into request extensions.
pub struct ProjectTokenAuth {
    token_service: ProjectTokenService,
}

impl ProjectTokenAuth {
    pub fn new(token_service: ProjectTokenService) -> Self {
        ProjectTokenAuth { token_service }
    }
}

/// Data inserted into request extensions for MCP handlers
#[derive(Debug, Clone)]
pub struct McpAuthContext {
    pub project_id: String,
}

impl<S, B> Transform<S, ServiceRequest> for ProjectTokenAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = ProjectTokenAuthMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(ProjectTokenAuthMiddleware {
            service: Rc::new(service),
            token_service: self.token_service.clone(),
        }))
    }
}

pub struct ProjectTokenAuthMiddleware<S> {
    service: Rc<S>,
    token_service: ProjectTokenService,
}

impl<S, B> Service<ServiceRequest> for ProjectTokenAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = Rc::clone(&self.service);
        let token_service = self.token_service.clone();

        Box::pin(async move {
            // Skip token validation for OPTIONS preflight requests (CORS)
            if req.method() == actix_web::http::Method::OPTIONS {
                return service.call(req).await.map(|res| res.map_into_left_body());
            }

            // Get Authorization header
            let auth_header = req
                .headers()
                .get("Authorization")
                .and_then(|h| h.to_str().ok());

            if let Some(auth_header) = auth_header {
                // Extract token from Bearer header
                match extract_bearer_token(auth_header) {
                    Ok(token) => {
                        // Validate project token and get project_id
                        match token_service.validate_token(&token).await {
                            Ok(project_id) => {
                                // Insert project_id into request extensions
                                req.extensions_mut().insert(McpAuthContext {
                                    project_id: project_id.clone(),
                                });
                                service.call(req).await.map(|res| res.map_into_left_body())
                            }
                            Err(_) => {
                                let response = HttpResponse::Unauthorized()
                                    .json(serde_json::json!({"error": "Invalid or expired project token"}));
                                Ok(req.into_response(response).map_into_right_body())
                            }
                        }
                    }
                    Err(_) => {
                        let response = HttpResponse::Unauthorized()
                            .json(serde_json::json!({"error": "Invalid authorization header format. Use: Bearer pkt_xxx"}));
                        Ok(req.into_response(response).map_into_right_body())
                    }
                }
            } else {
                let response = HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Missing authorization header. Use: Authorization: Bearer pkt_xxx"}));
                Ok(req.into_response(response).map_into_right_body())
            }
        })
    }
}

/// Extract McpAuthContext from request (after ProjectTokenAuth middleware)
pub fn extract_mcp_context(req: &actix_web::HttpRequest) -> Option<McpAuthContext> {
    req.extensions().get::<McpAuthContext>().cloned()
}

/// Rate Limiting Middleware
pub struct RateLimit {
    rate_limiter: RateLimiterService,
    config: RateLimitConfig,
}

impl RateLimit {
    pub fn new(rate_limiter: RateLimiterService, config: RateLimitConfig) -> Self {
        RateLimit {
            rate_limiter,
            config,
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for RateLimit
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = RateLimitMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RateLimitMiddleware {
            service: Rc::new(service),
            rate_limiter: self.rate_limiter.clone(),
            config: self.config.clone(),
        }))
    }
}

pub struct RateLimitMiddleware<S> {
    service: Rc<S>,
    rate_limiter: RateLimiterService,
    config: RateLimitConfig,
}

impl<S, B> Service<ServiceRequest> for RateLimitMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = Rc::clone(&self.service);
        let rate_limiter = self.rate_limiter.clone();
        let config = self.config.clone();

        Box::pin(async move {
            // Get client IP address
            let ip = req
                .connection_info()
                .realip_remote_addr()
                .unwrap_or("unknown")
                .to_string();

            // Check rate limit by IP
            match rate_limiter.check_ip_rate_limit(&ip, &config) {
                Ok((allowed, remaining, reset_time)) => {
                    if !allowed {
                        return Err(ErrorTooManyRequests(format!(
                            "Rate limit exceeded. Try again after {} seconds",
                            reset_time - std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_secs()
                        )));
                    }

                    // Add rate limit headers to response
                    let fut = service.call(req);
                    let mut res = fut.await?;

                    res.headers_mut().insert(
                        actix_web::http::header::HeaderName::from_static("x-ratelimit-limit"),
                        actix_web::http::header::HeaderValue::from_str(&config.max_requests.to_string())
                            .unwrap(),
                    );
                    res.headers_mut().insert(
                        actix_web::http::header::HeaderName::from_static("x-ratelimit-remaining"),
                        actix_web::http::header::HeaderValue::from_str(&remaining.to_string())
                            .unwrap(),
                    );
                    res.headers_mut().insert(
                        actix_web::http::header::HeaderName::from_static("x-ratelimit-reset"),
                        actix_web::http::header::HeaderValue::from_str(&reset_time.to_string())
                            .unwrap(),
                    );

                    Ok(res)
                }
                Err(e) => {
                    log::error!("Rate limit check failed: {}", e);
                    // On error, allow the request (fail open)
                    service.call(req).await
                }
            }
        })
    }
}

// ============================================================================
// DEPRECATION HEADERS MIDDLEWARE
// ============================================================================

/// Deprecation Headers Middleware
///
/// Adds deprecation headers to API responses when deprecated parameters are used.
/// Specifically targets the `node_type` parameter which is deprecated in favor of `definition_type`.
///
/// Headers added:
/// - `Deprecation: true` - Indicates the response uses deprecated fields
/// - `Sunset: <date>` - Indicates when the deprecated field will be removed
/// - `Link: <url>; rel="deprecation"` - Link to migration documentation
pub struct DeprecationHeaders;

impl<S, B> Transform<S, ServiceRequest> for DeprecationHeaders
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = DeprecationHeadersMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(DeprecationHeadersMiddleware {
            service: Rc::new(service),
        }))
    }
}

pub struct DeprecationHeadersMiddleware<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for DeprecationHeadersMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = Rc::clone(&self.service);

        // Check if request uses deprecated node_type parameter
        let uses_deprecated_param = req.query_string().contains("node_type=");

        // Check if request body might contain deprecated field (for POST requests)
        // Note: We can't easily inspect the body here, so we'll rely on query params
        // and add headers to all graph API responses as they return both fields
        let is_graph_api = req.path().contains("/graph/");
        let is_enrichment_rules_api = req.path().contains("/enrichment-rules/");

        Box::pin(async move {
            let mut res = service.call(req).await?;

            // Add deprecation headers if deprecated param is used or for graph/enrichment APIs
            if uses_deprecated_param || is_graph_api || is_enrichment_rules_api {
                // Deprecation header (RFC 8594)
                res.headers_mut().insert(
                    actix_web::http::header::HeaderName::from_static("deprecation"),
                    actix_web::http::header::HeaderValue::from_static("true"),
                );

                // Sunset header - deprecated node_type field will be removed in future version
                // Set to 6 months from now (approximately)
                res.headers_mut().insert(
                    actix_web::http::header::HeaderName::from_static("sunset"),
                    actix_web::http::header::HeaderValue::from_static("Sat, 01 Jul 2025 00:00:00 GMT"),
                );

                // Link header pointing to deprecation documentation
                res.headers_mut().insert(
                    actix_web::http::header::HeaderName::from_static("link"),
                    actix_web::http::header::HeaderValue::from_static(
                        "</docs/migration/schema-v2>; rel=\"deprecation\"; type=\"text/html\""
                    ),
                );

                // Custom header indicating which field is deprecated
                if uses_deprecated_param {
                    res.headers_mut().insert(
                        actix_web::http::header::HeaderName::from_static("x-deprecated-field"),
                        actix_web::http::header::HeaderValue::from_static("node_type"),
                    );
                    res.headers_mut().insert(
                        actix_web::http::header::HeaderName::from_static("x-preferred-field"),
                        actix_web::http::header::HeaderValue::from_static("definition_type"),
                    );
                }
            }

            Ok(res)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App, HttpResponse};
    use crate::utils::generate_token;

    async fn test_handler(user_id: web::ReqData<String>) -> HttpResponse {
        HttpResponse::Ok().json(serde_json::json!({
            "user_id": user_id.into_inner()
        }))
    }

    #[actix_web::test]
    async fn test_jwt_auth_middleware_valid_token() {
        let secret = "test_secret";
        let user_id = "test_user_123";
        let email = "test@example.com";

        let token = generate_token(user_id, email, secret, 24).unwrap();

        let app = test::init_service(
            App::new()
                .wrap(JwtAuth::new(secret.to_string()))
                .route("/test", web::get().to(test_handler)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/test")
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }

    #[actix_web::test]
    async fn test_jwt_auth_middleware_missing_token() {
        let secret = "test_secret";

        let app = test::init_service(
            App::new()
                .wrap(JwtAuth::new(secret.to_string()))
                .route("/test", web::get().to(test_handler)),
        )
        .await;

        let req = test::TestRequest::get().uri("/test").to_request();

        // Use try_call_service to handle middleware errors
        let result = test::try_call_service(&app, req).await;
        match result {
            Ok(resp) => {
                // If it returns a response, it should be 401
                assert_eq!(resp.status(), 401);
            }
            Err(e) => {
                // If it returns an error, verify it's an unauthorized error
                assert_eq!(e.to_string(), "Missing authorization header");
            }
        }
    }

    #[actix_web::test]
    async fn test_jwt_auth_middleware_invalid_token() {
        let secret = "test_secret";

        let app = test::init_service(
            App::new()
                .wrap(JwtAuth::new(secret.to_string()))
                .route("/test", web::get().to(test_handler)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/test")
            .insert_header(("Authorization", "Bearer invalid_token"))
            .to_request();

        // Use try_call_service to handle middleware errors
        let result = test::try_call_service(&app, req).await;
        match result {
            Ok(resp) => {
                // If it returns a response, it should be 401
                assert_eq!(resp.status(), 401);
            }
            Err(e) => {
                // If it returns an error, verify it's an unauthorized error
                assert!(e.to_string().contains("Invalid") || e.to_string().contains("authorization"));
            }
        }
    }
}
