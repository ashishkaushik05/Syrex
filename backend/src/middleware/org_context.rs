use crate::business::metadata::OrganizationId;
use actix_web::{
    Error, HttpMessage,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures_util::future::LocalBoxFuture;
use std::future::{Ready, ready};
use std::rc::Rc;
use uuid::Uuid;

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
    // 1. Try path parameter
    // Look for "org_id" in the path match info
    if let Some(org_id_str) = req.match_info().get("org_id") {
        if let Ok(uuid) = Uuid::parse_str(org_id_str) {
            return Some(OrganizationId(uuid));
        }
    }

    // 2. Try query parameter
    let query_string = req.query_string();
    if !query_string.is_empty() {
        for pair in query_string.split('&') {
            if let Some((key, value)) = pair.split_once('=') {
                if key == "org_id" {
                    if let Ok(uuid) = Uuid::parse_str(value) {
                        return Some(OrganizationId(uuid));
                    }
                }
            }
        }
    }

    // 3. Try header
    if let Some(header_value) = req.headers().get("X-Organization-Id") {
        if let Ok(header_str) = header_value.to_str() {
            if let Ok(uuid) = Uuid::parse_str(header_str) {
                return Some(OrganizationId(uuid));
            }
        }
    }

    None
}
