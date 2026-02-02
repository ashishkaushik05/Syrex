use crate::auth::models::Identity;
use crate::iam::models::PermissionKey;
use actix_web::error::ErrorForbidden;
use actix_web::{
    Error, HttpMessage,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures_util::future::LocalBoxFuture;
use std::future::{Ready, ready};
use std::rc::Rc;
use std::sync::Arc;

/// True PermissionGuard middleware using cached permissions from Identity
///
/// Usage:
/// ```
/// use crate::iam::models::PermissionKey;
/// .wrap(PermissionGuard::new(PermissionKey::AssetsWrite))
/// ```
///
/// This middleware:
/// 1. Extracts Identity from request extensions (set by AuthMiddleware)
/// 2. Checks if the cached permissions contain the required permission (O(1) lookup)
/// 3. Returns 403 Forbidden if permission is missing
///
/// Benefits:
/// - No DB hits per request (permissions cached in Identity)
/// - Automatic enforcement (impossible to forget)
/// - Type-safe with PermissionKey enum (compile-time checked)
/// - Zero allocation permission checks
pub struct PermissionGuard {
    permission: PermissionKey,
}

impl PermissionGuard {
    pub fn new(permission: PermissionKey) -> Self {
        Self { permission }
    }
}

impl<S, B> Transform<S, ServiceRequest> for PermissionGuard
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = PermissionGuardService<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(PermissionGuardService {
            service: Rc::new(service),
            permission: self.permission,
        }))
    }
}

pub struct PermissionGuardService<S> {
    service: Rc<S>,
    permission: PermissionKey,
}

impl<S, B> Service<ServiceRequest> for PermissionGuardService<S>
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
        let permission = self.permission;

        Box::pin(async move {
            // 1. Extract Arc<Identity> from request extensions (set by AuthMiddleware)
            let identity = req
                .extensions()
                .get::<Arc<Identity>>()
                .cloned() // Cheap Arc clone
                .ok_or_else(|| ErrorForbidden("Authentication required"))?;

            // 2. Check permission using cached permissions (O(1) HashSet lookup)
            if !identity.has_permission(permission) {
                return Err(ErrorForbidden(format!(
                    "Missing required permission: {}",
                    permission
                )));
            }

            // 3. Permission granted, proceed with request
            svc.call(req).await
        })
    }
}
