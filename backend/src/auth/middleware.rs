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
use std::sync::Arc;
use uuid::Uuid;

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
            // 1. Check for cookie or Bearer token
            let session_token = match req.cookie("syrex_session") {
                Some(c) => Some(c.value().to_string()),
                None => {
                    // Check Authorization header
                    req.headers()
                        .get("Authorization")
                        .and_then(|h| h.to_str().ok())
                        .and_then(|s| {
                            s.strip_prefix("Bearer ")
                                .map(|stripped| stripped.to_string())
                        })
                }
            };

            let token_str = match session_token {
                Some(ref t) => t.as_str(),
                None => {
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

            // 3. Validate Session and populate Identity with cached permissions
            let identity = match service::verify_session(pool, token_str).await {
                Ok(Some((session, user))) => {
                    use crate::business::metadata::UserId;
                    use crate::iam;

                    let user_id = UserId(session.user_id);

                    // Batch query: Get all orgs for user
                    let orgs: Vec<Uuid> = iam::repo::get_all_orgs_for_user(pool, user_id)
                        .await
                        .unwrap_or_default()
                        .into_iter()
                        .map(|org_id| org_id.0)
                        .collect();

                    // Batch query: Get all permissions across all orgs
                    let all_permissions = iam::repo::get_all_permissions_for_user(pool, user_id)
                        .await
                        .unwrap_or_default();

                    // Fetch organizational hierarchy for all orgs user is in
                    let ancestry = crate::org::repo::get_org_ancestry(
                        pool,
                        &orgs
                            .iter()
                            .map(|id| crate::business::metadata::OrganizationId(*id))
                            .collect::<Vec<_>>(),
                    )
                    .await
                    .unwrap_or_default();

                    let org_hierarchy: std::collections::HashMap<_, _> =
                        ancestry.into_iter().collect();

                    Arc::new(Identity {
                        user_id: session.user_id,
                        phone: user.phone,
                        orgs,
                        permissions: all_permissions, // No longer flattened
                        org_hierarchy,
                    })
                }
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
