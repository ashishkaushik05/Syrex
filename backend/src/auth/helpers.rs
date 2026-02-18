use super::errors::AuthError;
use super::models::Identity;
use crate::business::metadata::OrganizationId;
use actix_web::{HttpMessage, HttpRequest};

/// Extract Identity from request extensions
/// This is a convenience function to avoid repetitive code
pub fn get_identity(req: &HttpRequest) -> Result<std::sync::Arc<Identity>, AuthError> {
    req.extensions()
        .get::<std::sync::Arc<Identity>>()
        .cloned() // Cheap Arc clone
        .ok_or(AuthError::Unauthorized)
}

/// Extract OrganizationId from request extensions
/// This should be set by OrgContextMiddleware
pub fn get_org_context(req: &HttpRequest) -> Result<OrganizationId, AuthError> {
    req.extensions()
        .get::<OrganizationId>()
        .cloned()
        .ok_or(AuthError::Unauthorized)
}

/// Check if the authenticated user has a specific permission
/// Uses the cached permissions in Identity for O(1) lookup
pub fn has_permission(req: &HttpRequest, permission: crate::iam::models::PermissionKey) -> bool {
    if let Ok(org_id) = get_org_context(req) {
        req.extensions()
            .get::<std::sync::Arc<Identity>>()
            .map(|identity| identity.has_permission(org_id, permission))
            .unwrap_or(false)
    } else {
        // If no org context is present, we cannot verify org-scoped permissions
        false
    }
}

/// Require a specific permission, returning error if not present
pub fn require_permission(
    req: &HttpRequest,
    permission: crate::iam::models::PermissionKey,
) -> Result<(), AuthError> {
    if !has_permission(req, permission) {
        return Err(AuthError::Forbidden);
    }
    Ok(())
}
