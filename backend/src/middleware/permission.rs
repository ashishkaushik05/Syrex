use crate::auth::models::Identity;
use crate::business::metadata::OrganizationId;
use crate::iam::models::PermissionKey;
use actix_web::{
    Error, HttpMessage, HttpResponse,
    body::EitherBody,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures_util::future::LocalBoxFuture;
use std::future::{Ready, ready};
use std::rc::Rc;
use std::sync::Arc;
use uuid::Uuid;

/// True PermissionGuard middleware using cached permissions from Identity
/// 
/// **Org Context Extraction Strategy:**
/// 
/// This middleware intelligently extracts the organization context for permission checks:
/// 
/// 1. **For `/orgs/*` routes**: The `{id}` parameter IS the org_id itself
///    - Example: `GET /orgs/123` → org_id = 123
///    
/// 2. **For other entity routes** (outlets, complaints, etc.): 
///    - Must provide org_id via query parameter `?org_id=X` or header `X-Organization-Id`
///    - Example: `GET /outlets/456?org_id=123`
///    - Without org context → performs GLOBAL permission check (user has permission in ANY org)
///    
/// 3. **For list endpoints** (no specific entity):
///    - Performs GLOBAL permission check
///    - Handler is responsible for filtering results based on user's accessible orgs
///    - Example: `GET /orgs` → checks if user has OrgView in ANY organization
/// 
/// **Permission Checking:**
/// 
/// - **Scoped Check** (org_id present): `identity.has_permission(org_id, permission)`
///   - Checks if user has permission in the specific org OR any parent org (hierarchical)
///   
/// - **Global Check** (no org_id): User has permission in AT LEAST ONE org
///   - Used for list endpoints where handler filters results
/// 
/// **Benefits:**
/// - No DB hits per request (permissions cached in Identity)
/// - Automatic enforcement (impossible to forget)
/// - Type-safe with PermissionKey enum (compile-time checked)
/// - Zero allocation permission checks
/// - Supports hierarchical permission inheritance
///
/// Usage:
/// ```rust
/// use crate::iam::models::PermissionKey;
/// .wrap(PermissionGuard::new(PermissionKey::AssetsWrite))
/// ```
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
    type Response = ServiceResponse<EitherBody<B>>;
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
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();
        let permission = self.permission;

        Box::pin(async move {
            // 1. Extract Arc<Identity> from request extensions (set by AuthMiddleware)
            let identity = {
                req.extensions().get::<Arc<Identity>>().cloned() // Cheap Arc clone
            };
            let identity = match identity {
                Some(id) => id,
                None => {
                    let res = HttpResponse::Forbidden().body("Authentication required");
                    return Ok(req.into_response(res).map_into_right_body());
                }
            };

            // 2. Extract OrganizationId from matched route parameters (AFTER routing)
            // 2. Extract OrganizationId from request (if any)
            let org_id_opt = extract_org_id_from_request(&req);

            // 3. Permission check
            let has_permission = if let Some(org_id) = org_id_opt {
                // Scoped check: User must have permission in THIS organization
                // First, inject org_id for downstream handlers
                req.extensions_mut().insert(org_id);
                let has = identity.has_permission(org_id, permission);
                tracing::debug!(
                    "PermissionGuard: Scoped check for user {} in org {}: {} -> {}",
                    identity.user_id,
                    org_id.0,
                    permission,
                    has
                );
                has
            } else {
                // Global check: User must have this permission in AT LEAST ONE organization
                // This allows access to global list endpoints (e.g. /api/v1/orgs)
                // The handler itself is responsible for filtering data based on permissions.
                let has = identity
                    .permissions
                    .values()
                    .any(|perms| perms.contains(&permission));

                tracing::debug!(
                    "PermissionGuard: Global check for user {}: {} -> {}",
                    identity.user_id,
                    permission,
                    has
                );

                if !has {
                    for (oid, perms) in &identity.permissions {
                        tracing::debug!(
                            "PermissionGuard: User {} in org {} has {} permissions: {:?}",
                            identity.user_id,
                            oid.0,
                            perms.len(),
                            perms.iter().map(|p| p.as_str()).collect::<Vec<_>>()
                        );
                    }
                }
                has
            };

            if !has_permission {
                let msg = if let Some(org_id) = org_id_opt {
                    format!(
                        "Missing required permission: {} in org {}",
                        permission, org_id.0
                    )
                } else {
                    format!(
                        "Missing required permission: {} (Global context)",
                        permission
                    )
                };

                let res = HttpResponse::Forbidden().body(msg);
                return Ok(req.into_response(res).map_into_right_body());
            }

            // 5. Permission granted, proceed with request
            let res = svc.call(req).await?;
            Ok(res.map_into_left_body())
        })
    }
}

/// Extract org_id from request after route matching has occurred
/// Intelligently determines if path parameters represent an org_id based on route context
fn extract_org_id_from_request(req: &ServiceRequest) -> Option<OrganizationId> {
    let match_info = req.match_info();
    let path = req.path();

    // Strategy 1: Check for explicit org_id parameter (highest priority)
    if let Some(id_str) = match_info.get("org_id") {
        if let Ok(uuid) = Uuid::parse_str(id_str) {
            tracing::debug!(
                "PermissionGuard: Extracted org_id from path param 'org_id': {}",
                uuid
            );
            return Some(OrganizationId(uuid));
        }
    }

    // Strategy 2: For /orgs/* routes, {id} parameter IS the org_id
    if path.contains("/orgs/") {
        if let Some(id_str) = match_info.get("id") {
            if let Ok(uuid) = Uuid::parse_str(id_str) {
                tracing::debug!(
                    "PermissionGuard: Extracted org_id from /orgs/ route param 'id': {}",
                    uuid
                );
                return Some(OrganizationId(uuid));
            }
        }
    }

    // Strategy 3: Try query parameter
    if let Some(org_id) = extract_from_query(req) {
        tracing::debug!("PermissionGuard: Extracted org_id from query: {}", org_id.0);
        return Some(org_id);
    }

    // Strategy 4: Try header
    if let Some(org_id) = extract_from_header(req) {
        tracing::debug!(
            "PermissionGuard: Extracted org_id from header: {}",
            org_id.0
        );
        return Some(org_id);
    }

    // For other routes (outlets, complaints, etc.), org_id must be provided via query/header
    // or the route uses global permission checking
    tracing::debug!(
        "PermissionGuard: No org_id found for path: {} (will use global check)",
        path
    );
    None
}

/// Extract org_id from query parameter
fn extract_from_query(req: &ServiceRequest) -> Option<OrganizationId> {
    req.uri().query().and_then(|query| {
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .filter(|(k, _)| *k == "org_id")
            .find_map(|(_, v)| Uuid::parse_str(v).ok())
            .map(OrganizationId)
    })
}

/// Extract org_id from X-Organization-Id header
fn extract_from_header(req: &ServiceRequest) -> Option<OrganizationId> {
    req.headers()
        .get("X-Organization-Id")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
        .map(OrganizationId)
}
