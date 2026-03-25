use std::sync::Arc;

use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    error::ErrorUnauthorized,
    web, Error, HttpMessage,
};
use futures_util::future::LocalBoxFuture;

use crate::{domain::UserId, infrastructure::JwksProvider};

pub struct JwtAuthMiddleware {
    jwks_provider: Arc<JwksProvider>,
}

impl JwtAuthMiddleware {
    pub fn new(jwks_provider: Arc<JwksProvider>) -> Self {
        Self { jwks_provider }
    }
}

impl<S, B> Transform<S, ServiceRequest> for JwtAuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = JwtAuthMiddlewareService<S>;
    type Future = std::future::Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        std::future::ready(Ok(JwtAuthMiddlewareService {
            service,
            jwks_provider: self.jwks_provider.clone(),
        }))
    }
}

pub struct JwtAuthMiddlewareService<S> {
    service: S,
    jwks_provider: Arc<JwksProvider>,
}

impl<S, B> Service<ServiceRequest> for JwtAuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let jwks_provider = self.jwks_provider.clone();

        // Extract token from Authorization header
        let token = req
            .headers()
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "));

        let token = match token {
            Some(t) => t.to_string(),
            None => {
                return Box::pin(async move {
                    Err(ErrorUnauthorized("Missing or invalid Authorization header"))
                });
            }
        };

        // Verify token
        let claims = match jwks_provider.verify_token(&token) {
            Ok(c) => c,
            Err(e) => {
                return Box::pin(async move {
                    Err(ErrorUnauthorized(format!("Invalid token: {}", e)))
                });
            }
        };

        // Insert user_id into request extensions
        let user_id = UserId(claims.sub);
        req.extensions_mut().insert(user_id.clone());

        let fut = self.service.call(req);
        Box::pin(async move {
            let res = fut.await?;
            Ok(res)
        })
    }
}

// Extractor for UserId from request
pub fn extract_user_id(req: &ServiceRequest) -> Option<UserId> {
    req.extensions().get::<UserId>().cloned()
}
