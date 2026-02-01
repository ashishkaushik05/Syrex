use crate::auth::models::Identity;
use crate::business::metadata::{OrganizationId, UserId};
use crate::iam::service;
use actix_web::{
    Error, FromRequest, HttpMessage, HttpRequest, dev::Payload, error::ErrorUnauthorized,
};
use futures_util::future::{Ready, ready};
use sqlx::PgPool;
use std::future::Future;
use std::pin::Pin;

/// Guard that requires a specific permission for the authenticated user
///
/// Usage:
/// ```rust
/// #[get("/endpoint")]
/// async fn handler(
///     pool: web::Data<PgPool>,
///     _auth: RequirePermission,
/// ) -> Result<HttpResponse, Error> {
///     // Permission already checked
/// }
/// ```
pub struct RequirePermission {
    pub user_id: UserId,
    pub org_id: OrganizationId,
}

impl RequirePermission {
    /// Create a new permission requirement
    ///
    /// Note: The permission string must be set via request extensions
    /// before this extractor runs. Use `with_permission()` helper.
    pub fn with_permission(
        permission: &'static str,
    ) -> impl Fn(HttpRequest) -> Ready<Result<Self, Error>> {
        move |req: HttpRequest| {
            // This is a factory function that returns a closure
            // The actual extraction happens in FromRequest
            ready(Err(ErrorUnauthorized("Use FromRequest implementation")))
        }
    }
}

impl FromRequest for RequirePermission {
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();

        Box::pin(async move {
            // 1. Extract identity from request extensions
            let identity = req
                .extensions()
                .get::<Identity>()
                .cloned()
                .ok_or_else(|| ErrorUnauthorized("Authentication required"))?;

            // 2. Extract org_id from query parameters
            let query_string = req.query_string();
            let org_id = extract_org_id_from_query(query_string)
                .ok_or_else(|| ErrorUnauthorized("org_id query parameter required"))?;

            // 3. Get permission from request extensions (set by wrapper)
            let permission = req
                .extensions()
                .get::<PermissionKey>()
                .map(|p| p.0)
                .ok_or_else(|| ErrorUnauthorized("Permission not configured"))?;

            // 4. Get database pool
            let pool = req
                .app_data::<actix_web::web::Data<PgPool>>()
                .ok_or_else(|| ErrorUnauthorized("Database pool not available"))?;

            // 5. Check permission
            let allowed =
                service::can(pool.get_ref(), UserId(identity.user_id), org_id, permission)
                    .await
                    .map_err(|_| ErrorUnauthorized("Permission check failed"))?;

            if !allowed {
                return Err(ErrorUnauthorized(format!(
                    "{} permission required",
                    permission
                )));
            }

            Ok(RequirePermission {
                user_id: UserId(identity.user_id),
                org_id,
            })
        })
    }
}

/// Helper struct to store permission key in request extensions
#[derive(Clone)]
struct PermissionKey(&'static str);

/// Extract org_id from query string
fn extract_org_id_from_query(query: &str) -> Option<OrganizationId> {
    // Parse query string manually to extract org_id
    for param in query.split('&') {
        if let Some((key, value)) = param.split_once('=') {
            if key == "org_id" {
                if let Ok(uuid) = uuid::Uuid::parse_str(value) {
                    return Some(OrganizationId(uuid));
                }
            }
        }
    }
    None
}

/// Middleware wrapper to set permission in request extensions
///
/// This is a simpler approach - we'll use a different pattern
/// Instead, we'll create specific extractors for each permission
pub struct ReportViewGuard;

impl FromRequest for ReportViewGuard {
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();

        Box::pin(async move {
            // 1. Extract identity
            let identity = req
                .extensions()
                .get::<Identity>()
                .cloned()
                .ok_or_else(|| ErrorUnauthorized("Authentication required"))?;

            // 2. Extract org_id from query
            let query_string = req.query_string();
            let org_id = extract_org_id_from_query(query_string)
                .ok_or_else(|| ErrorUnauthorized("org_id query parameter required"))?;

            // 3. Get database pool
            let pool = req
                .app_data::<actix_web::web::Data<PgPool>>()
                .ok_or_else(|| ErrorUnauthorized("Database pool not available"))?;

            // 4. Check report.view permission
            let allowed = service::can(
                pool.get_ref(),
                UserId(identity.user_id),
                org_id,
                "report.view",
            )
            .await
            .map_err(|_| ErrorUnauthorized("Permission check failed"))?;

            if !allowed {
                return Err(ErrorUnauthorized("report.view permission required"));
            }

            Ok(ReportViewGuard)
        })
    }
}
