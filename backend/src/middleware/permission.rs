use crate::auth::models::Identity;
use crate::business::metadata::{OrganizationId, UserId};
use crate::iam;
use actix_web::error::ErrorForbidden;
use actix_web::{
    Error, HttpRequest, HttpResponse,
    dev::{ServiceRequest, ServiceResponse},
};
use sqlx::PgPool;
use std::future::{Ready, ready};

/// PermissionGuard middleware factory
///
/// Usage:
/// ```
/// .wrap(PermissionGuard::new("assets:write"))
/// ```
pub struct PermissionGuard {
    permission: &'static str,
}

impl PermissionGuard {
    pub fn new(permission: &'static str) -> Self {
        Self { permission }
    }

    /// Check if the authenticated user has the required permission
    /// This is called during request processing
    pub async fn check_permission(
        req: &HttpRequest,
        pool: &PgPool,
        permission: &str,
    ) -> Result<(), Error> {
        // 1. Extract Identity from request extensions
        let identity = req
            .extensions()
            .get::<Identity>()
            .cloned()
            .ok_or_else(|| ErrorForbidden("Authentication required"))?;

        // 2. Extract org_id from request path or query
        // For now, we'll look for it in request extensions (set by route handlers)
        let org_id = req
            .extensions()
            .get::<OrganizationId>()
            .cloned()
            .ok_or_else(|| ErrorForbidden("Organization context required"))?;

        // 3. Check permission using IAM service
        let user_id = UserId(identity.user_id);
        let has_permission = iam::service::can(pool, user_id, org_id, permission)
            .await
            .map_err(|e| ErrorForbidden(format!("Permission check failed: {}", e)))?;

        if !has_permission {
            return Err(ErrorForbidden(format!(
                "Missing required permission: {}",
                permission
            )));
        }

        Ok(())
    }
}

// Note: Full middleware implementation would require implementing the Transform and Service traits
// For now, this provides the core permission checking logic that can be called from route handlers
