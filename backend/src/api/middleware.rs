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
use crate::services::{RateLimiterService, RateLimitConfig};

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
