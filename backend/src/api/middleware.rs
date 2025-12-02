/// API middleware
///
/// This module provides middleware for JWT authentication
/// and other cross-cutting concerns.

use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    error::ErrorUnauthorized,
    Error, HttpMessage,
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
    type Response = ServiceResponse<B>;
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
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = Rc::clone(&self.service);
        let jwt_secret = self.jwt_secret.clone();

        Box::pin(async move {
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
                                service.call(req).await
                            }
                            Err(_) => Err(ErrorUnauthorized("Invalid token")),
                        }
                    }
                    Err(_) => Err(ErrorUnauthorized("Invalid authorization header")),
                }
            } else {
                Err(ErrorUnauthorized("Missing authorization header"))
            }
        })
    }
}

/// Extract user ID from request (after JWT middleware)
pub fn extract_user_id(req: &ServiceRequest) -> Option<String> {
    req.extensions().get::<String>().cloned()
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

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 401);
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

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 401);
    }
}
