use super::models::{
    AssignEngineerRequest, CreateComplaintRequest, ListComplaintsQuery, UpdateComplaintRequest,
};

// ... (existing imports)

/// Purpose: Update details of a complaint
/// Inputs: pool, complaint ID, request body
/// Output: HTTP 200 with updated complaint
/// Errors: 400 Bad Request, 404 Not Found, 500 Internal Server Error
pub async fn update_complaint(
    pool: web::Data<PgPool>,
    id: web::Path<ComplaintId>,
    req: ValidatedJson<UpdateComplaintRequest>,
) -> Result<impl Responder, AuthError> {
    let complaint = service::update_complaint(&pool, id.into_inner(), req.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(complaint))
}

/// Purpose: Create warranty from complaint
/// Inputs: pool, complaint ID, request body
/// Output: HTTP 201 with created warranty
/// Errors: 400 Bad Request, 404 Not Found, 409 Conflict, 500 Internal Server Error
pub async fn create_warranty(
    pool: web::Data<PgPool>,
    id: web::Path<ComplaintId>,
    req: ValidatedJson<super::models::CreateWarrantyFromComplaintRequest>,
) -> Result<impl Responder, AuthError> {
    let warranty =
        service::create_warranty_from_complaint(&pool, id.into_inner(), req.into_inner())
            .await
            .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Created().json(warranty))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/complaints")
            // Consolidating root resource
            .service(
                web::resource("")
                    .route(
                        web::get()
                            .to(list_complaints)
                            .wrap(PermissionGuard::new(PermissionKey::ComplaintRead)),
                    )
                    .route(
                        web::post()
                            .to(create_complaint)
                            .wrap(PermissionGuard::new(PermissionKey::ComplaintWrite)),
                    ),
            )
            // Consolidating /{id} resource
            .service(
                web::resource("/{id}")
                    .route(
                        web::get()
                            .to(get_complaint)
                            .wrap(PermissionGuard::new(PermissionKey::ComplaintRead)),
                    )
                    .route(
                        web::patch()
                            .to(update_complaint)
                            .wrap(PermissionGuard::new(PermissionKey::ComplaintWrite)),
                    ),
            )
            .service(
                web::resource("/{id}/assign")
                    .route(web::patch().to(assign_engineer))
                    .wrap(PermissionGuard::new(PermissionKey::ComplaintWrite)),
            )
            .service(
                web::resource("/{id}/resolve")
                    .route(web::patch().to(resolve_complaint))
                    .wrap(PermissionGuard::new(PermissionKey::ComplaintWrite)),
            )
            .service(
                web::resource("/{id}/reject")
                    .route(web::patch().to(reject_complaint))
                    .wrap(PermissionGuard::new(PermissionKey::ComplaintWrite)),
            )
            .service(
                web::resource("/{id}/close")
                    .route(web::patch().to(close_complaint))
                    .wrap(PermissionGuard::new(PermissionKey::ComplaintWrite)),
            )
            .service(
                web::resource("/{id}/warranty")
                    .route(web::post().to(create_warranty))
                    .wrap(PermissionGuard::new(PermissionKey::WarrantyWrite)), // Requires WarrantyWrite
            ),
    );
}

use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::{ComplaintId, UserId};
use crate::common::validation::{ValidatedJson, ValidatedQuery};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, Responder, web};
use sqlx::PgPool;

/// Purpose: Create a new complaint
/// Inputs: pool, request body
/// Output: HTTP 201 with created complaint
/// Errors: 400 Bad Request, 500 Internal Server Error
pub async fn create_complaint(
    pool: web::Data<PgPool>,
    req: ValidatedJson<CreateComplaintRequest>,
) -> Result<impl Responder, AuthError> {
    let mut req = req.into_inner();
    // Sanitize text fields
    use crate::common::sanitize::Sanitize;
    req.description.sanitize();
    req.customer_name.sanitize();
    if let Some(addr) = &mut req.address {
        addr.sanitize();
    }

    let complaint = service::create_complaint(&pool, req)
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Created().json(complaint))
}

/// Purpose: Get complaint by ID
/// Inputs: pool, complaint ID
/// Output: HTTP 200 with complaint or 404 Not Found
/// Errors: 404 Not Found, 500 Internal Server Error
pub async fn get_complaint(
    pool: web::Data<PgPool>,
    id: web::Path<ComplaintId>,
) -> Result<impl Responder, AuthError> {
    let complaint = service::get_complaint(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    match complaint {
        Some(c) => Ok(HttpResponse::Ok().json(c)),
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

/// Purpose: List complaints with optional filters
/// Inputs: pool, query parameters
/// Output: HTTP 200 with list of complaints
/// Errors: 500 Internal Server Error
pub async fn list_complaints(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ListComplaintsQuery>,
) -> Result<impl Responder, AuthError> {
    let query = query.into_inner();
    let limit = query.limit.unwrap_or(20);
    let offset = query.offset.unwrap_or(0);

    let (complaints, total) = service::list_complaints(
        &pool,
        query.asset_id,
        query.outlet_id,
        query.status,
        Some(limit),
        Some(offset),
        query.search,
    )
    .await
    .map_err(|e| -> AuthError { e.into() })?;

    let response = crate::common::models::PaginatedResponse {
        data: complaints,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

/// Purpose: Assign engineer to complaint
/// Inputs: pool, complaint ID, assignment request
/// Output: HTTP 200 with updated complaint
/// Errors: 400 Bad Request, 404 Not Found, 500 Internal Server Error
pub async fn assign_engineer(
    pool: web::Data<PgPool>,
    id: web::Path<ComplaintId>,
    req: ValidatedJson<AssignEngineerRequest>,
) -> Result<impl Responder, AuthError> {
    let complaint = service::assign_engineer(&pool, id.into_inner(), req.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(complaint))
}

/// Purpose: Resolve complaint
/// Inputs: pool, complaint ID
/// Output: HTTP 200 with updated complaint
/// Errors: 400 Bad Request, 404 Not Found, 500 Internal Server Error
pub async fn resolve_complaint(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    id: web::Path<ComplaintId>,
) -> Result<impl Responder, AuthError> {
    let identity = req
        .extensions()
        .get::<std::sync::Arc<crate::auth::models::Identity>>()
        .cloned();
    let user_id = identity.map(|id| UserId(id.user_id));

    let complaint = service::resolve_complaint(&pool, id.into_inner(), user_id)
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(complaint))
}

/// Purpose: Reject complaint
/// Inputs: pool, complaint ID
/// Output: HTTP 200 with updated complaint
/// Errors: 400 Bad Request, 404 Not Found, 500 Internal Server Error
pub async fn reject_complaint(
    pool: web::Data<PgPool>,
    id: web::Path<ComplaintId>,
) -> Result<impl Responder, AuthError> {
    let complaint = service::reject_complaint(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(complaint))
}

/// Purpose: Close complaint
/// Inputs: pool, complaint ID
/// Output: HTTP 200 with updated complaint
/// Errors: 400 Bad Request, 404 Not Found, 500 Internal Server Error
pub async fn close_complaint(
    pool: web::Data<PgPool>,
    id: web::Path<ComplaintId>,
) -> Result<impl Responder, AuthError> {
    let complaint = service::close_complaint(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(complaint))
}
