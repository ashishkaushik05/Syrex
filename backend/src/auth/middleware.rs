use crate::auth::models::Identity;
use crate::auth::service;
use actix_web::{
    Error, HttpMessage,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
    web,
};
use futures_util::future::LocalBoxFuture;
use sqlx::PgPool;
use std::future::{Ready, ready};
use std::rc::Rc;

// There are two parts to Actix middleware:
// 1. The factory (AuthMiddleware) which creates the service
// 2. The service (AuthMiddlewareService) which processes requests

pub struct AuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = AuthMiddlewareService<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService {
            service: Rc::new(service),
        }))
    }
}

pub struct AuthMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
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
        let svc = self.service.clone();

        Box::pin(async move {
            // 1. Check for cookie
            let session_cookie = match req.cookie("syrex_session") {
                Some(c) => c,
                None => {
                    // No cookie -> Anonymous. Proceed.
                    // If route requires auth, it will check for Identity presence later.
                    return svc.call(req).await;
                }
            };

            // 2. Get DB pool
            let pool = match req.app_data::<web::Data<PgPool>>() {
                Some(pool) => pool,
                None => {
                    eprintln!("AuthMiddleware: PgPool not found in app_data");
                    return Err(actix_web::error::ErrorInternalServerError(
                        "Configuration Error",
                    ));
                }
            };

            // 3. Validate Session
            // Note: service::validate_session does not fetch User struct yet, just Session.
            // We might want to fetch User to get phone number for Identity.
            let identity = match service::verify_session(pool, session_cookie.value()).await {
                Ok(Some(session)) => Identity {
                    user_id: session.user_id,
                    phone: "unknown".to_string(), // TODO: Fetch from user if needed, or join in repo
                },
                Ok(None) => {
                    // Session not found / expired
                    return svc.call(req).await;
                }
                Err(_) => {
                    // DB error etc. Treat as anonymous
                    return svc.call(req).await;
                }
            };

            req.extensions_mut().insert(identity);

            svc.call(req).await
        })
    }
}
