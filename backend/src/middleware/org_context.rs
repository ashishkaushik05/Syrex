use crate::business::metadata::OrganizationId;
use actix_web::{
    Error, HttpMessage,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures_util::future::LocalBoxFuture;
use std::future::{Ready, ready};
use std::rc::Rc;
use uuid::Uuid;

/// DEPRECATED: OrgContextMiddleware
///
/// This middleware attempted to extract OrganizationId from path parameters
/// at the global scope level. However, it executes BEFORE Actix-Web matches
/// routes, so path parameters like {id} are not yet available.
///
/// **Solution**: PermissionGuard now extracts org_id directly from matched
/// route parameters AFTER routing has occurred. This is more reliable and
/// requires no separate middleware.
///
/// **Status**: This middleware is kept for reference but is NO LONGER USED.
/// It has been removed from the global /api/v1 scope in api/mod.rs.
///
/// **Date**: February 15, 2026
///
/// Middleware to extract and set OrganizationId in request extensions
/// This ensures org_id is available for permission checks
///
/// Extraction order:
/// 1. Path parameter: /api/orgs/{org_id}/...
/// 2. Query parameter: ?org_id=...
/// 3. Header: X-Organization-Id
pub struct OrgContextMiddleware;

impl<S, B> Transform<S, ServiceRequest> for OrgContextMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = OrgContextMiddlewareService<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(OrgContextMiddlewareService {
            service: Rc::new(service),
        }))
    }
}

pub struct OrgContextMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for OrgContextMiddlewareService<S>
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
            // Try to extract org_id from various sources
            let org_id = extract_org_id(&req);

            // If found, set it in extensions for downstream use
            if let Some(org_id) = org_id {
                req.extensions_mut().insert(org_id);
            }

            svc.call(req).await
        })
    }
}

/// Extract org_id from request in order of priority:
/// 1. Path parameter (e.g., /api/orgs/{org_id}/...)
/// 2. Query parameter (?org_id=...)
/// 3. Header (X-Organization-Id)
fn extract_org_id(req: &ServiceRequest) -> Option<OrganizationId> {
    // 1. Try path match info (if available)
    let match_info = req.match_info();
    let org_id_opt = match_info.get("org_id").or_else(|| match_info.get("id"));

    if let Some(org_id_str) = org_id_opt
        && let Ok(uuid) = Uuid::parse_str(org_id_str)
    {
        tracing::debug!("Extracted org_id from match_info: {}", uuid);
        return Some(OrganizationId(uuid));
    }

    // 2. Manual Path Parsing Fallback (for Middleware running before router)
    // Heuristic: Look for "/orgs/<UUID>" segment
    let path = req.path();
    tracing::debug!("Analyzing path for UUID: {}", path);

    let segments: Vec<&str> = path.split('/').collect();
    // iterate window of 2 to find "orgs" -> "uuid"
    for window in segments.windows(2) {
        if let [prev, curr] = window {
            if *prev == "orgs" {
                if let Ok(uuid) = Uuid::parse_str(curr) {
                    tracing::debug!("Extracted org_id from path manual parse: {}", uuid);
                    return Some(OrganizationId(uuid));
                }
            }
        }
    }

    tracing::debug!("Path match_info did not contain org_id or id. Trying query/header.");

    // 2. Try query parameter
    if let Some(org_id) = req.uri().query().and_then(|query| {
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .filter(|(k, _)| *k == "org_id")
            .find_map(|(_, v)| Uuid::parse_str(v).ok())
            .map(OrganizationId)
    }) {
        return Some(org_id);
    }

    // 3. Try header
    req.headers()
        .get("X-Organization-Id")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
        .map(OrganizationId)
}
