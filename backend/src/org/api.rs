use super::models::{CreateOrgRequest, ListOrgsFilters, UpdateOrgRequest};
use super::service;
use crate::auth::errors::AuthError;
use crate::auth::helpers::get_identity;
use crate::business::metadata::{OrganizationId, UserId};
use crate::common::models::{PaginatedResponse, PaginationParams}; // Added imports
use crate::common::validation::{ValidatedJson, ValidatedQuery};
use crate::iam::models::PermissionKey;
use actix_web::{HttpRequest, HttpResponse, Responder, web};
use sqlx::PgPool;
use uuid::Uuid;

/// Purpose: Create a new organization
/// Inputs: pool, request body
/// Output: HTTP 201 with created organization
/// Errors: 400 Bad Request, 403 Forbidden, 500 Internal Server Error
pub async fn create_org(
    pool: web::Data<PgPool>,
    req: ValidatedJson<CreateOrgRequest>,
    http_req: HttpRequest,
) -> Result<impl Responder, AuthError> {
    tracing::debug!("api::create_org handler called");
    let identity = get_identity(&http_req)?;
    let req_inner = req.into_inner();

    // Permission check: Creating an organization requires org:manage permission
    // For root companies (no parent), check if user has org:manage in ANY of their orgs
    // EXCEPTION: Allow creating first root company if user has no orgs yet (bootstrap)
    // For child orgs, check if user has org:manage in the parent org
    if req_inner.parent_id.is_none() {
        // Creating root company
        // Allow if: user has no orgs (bootstrap) OR user has org:manage in any org
        if !identity.orgs.is_empty() {
            let has_admin_permission = identity.orgs.iter().any(|org_uuid| {
                identity.has_permission(OrganizationId(*org_uuid), PermissionKey::OrgManage)
            });

            if !has_admin_permission {
                return Err(AuthError::Forbidden);
            }
        }
        // If user has no orgs, allow root creation (bootstrap scenario)
    } else {
        // Creating child org - check permission in parent org
        let parent_id = req_inner.parent_id.unwrap();
        if !identity.has_permission(parent_id, PermissionKey::OrgManage) {
            return Err(AuthError::Forbidden);
        }
    }

    let org = service::create_org(&pool, UserId(identity.user_id), req_inner)
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Created().json(org))
}

/// Purpose: Get organization by ID
/// Inputs: pool, organization ID
/// Output: HTTP 200 with organization or 404 Not Found
/// Errors: 404 Not Found, 500 Internal Server Error
pub async fn get_org(
    pool: web::Data<PgPool>,
    id: web::Path<OrganizationId>,
) -> Result<impl Responder, AuthError> {
    let org = service::get_org(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    match org {
        Some(o) => Ok(HttpResponse::Ok().json(o)),
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

/// Purpose: List organizations with optional filters
/// Inputs: pool, query parameters
/// Output: HTTP 200 with list of organizations
/// Errors: 500 Internal Server Error
/// Purpose: List organizations with optional filters
/// Inputs: pool, query parameters
/// Output: HTTP 200 with list of organizations
/// Errors: 500 Internal Server Error
pub async fn list_orgs(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<PaginationParams>,
    filters: ValidatedQuery<ListOrgsFilters>,
) -> Result<HttpResponse, AuthError> {
    let query = query.into_inner();
    let filters = filters.into_inner();

    tracing::info!("list_orgs handler called");

    let limit = query.get_limit();
    let offset = query.get_offset();

    tracing::info!(
        "Calling service::list_orgs with limit={}, offset={}",
        limit,
        offset
    );

    let (orgs, total) = service::list_orgs(
        &pool,
        filters.org_type,
        filters.parent_id,
        filters.search.clone(),
        filters.include_deleted,
        filters.status,
        Some(limit),
        Some(offset),
    )
    .await
    .map_err(|e| -> AuthError { e.into() })?;

    let response = PaginatedResponse {
        data: orgs,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };
    Ok(HttpResponse::Ok().json(response))
}

/// Purpose: Update organization
/// Inputs: pool, organization ID, update request
/// Output: HTTP 200 with updated organization
/// Errors: 400 Bad Request, 404 Not Found, 500 Internal Server Error
pub async fn update_org(
    pool: web::Data<PgPool>,
    id: web::Path<OrganizationId>,
    req: ValidatedJson<UpdateOrgRequest>,
) -> Result<impl Responder, AuthError> {
    let org = service::update_org(&pool, id.into_inner(), req.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(org))
}

/// Purpose: Soft delete organization
/// Inputs: pool, organization ID
/// Output: HTTP 200 with deleted organization
/// Errors: 404 Not Found, 500 Internal Server Error
pub async fn delete_org(
    pool: web::Data<PgPool>,
    id: web::Path<OrganizationId>,
) -> Result<impl Responder, AuthError> {
    let org = service::delete_org(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(org))
}

/// Purpose: Assign user to organization
/// Inputs: pool, organization ID, user ID
/// Output: HTTP 204 No Content
/// Errors: 400 Bad Request, 404 Not Found, 500 Internal Server Error
pub async fn assign_user(
    pool: web::Data<PgPool>,
    path: web::Path<(OrganizationId, Uuid)>,
) -> Result<impl Responder, AuthError> {
    let (org_id, user_id) = path.into_inner();

    service::assign_user(&pool, user_id, org_id)
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::NoContent().finish())
}

/// Purpose: Unassign user from organization
/// Inputs: pool, organization ID, user ID
/// Output: HTTP 204 No Content
/// Errors: 500 Internal Server Error
pub async fn unassign_user(
    pool: web::Data<PgPool>,
    path: web::Path<(OrganizationId, Uuid)>,
) -> Result<impl Responder, AuthError> {
    let (org_id, user_id) = path.into_inner();

    service::unassign_user(&pool, user_id, org_id)
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::NoContent().finish())
}

/// Purpose: List users for organization
/// Inputs: pool, organization ID
/// Output: HTTP 200 with list of user IDs
/// Errors: 500 Internal Server Error
pub async fn list_users_for_org(
    pool: web::Data<PgPool>,
    id: web::Path<OrganizationId>,
) -> Result<impl Responder, AuthError> {
    let users = service::list_users_for_org(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(users))
}

/// Purpose: Restore soft-deleted organization
/// Inputs: pool, organization ID
/// Output: HTTP 200 with restored organization
/// Errors: 404 Not Found, 500 Internal Server Error
pub async fn restore_org(
    pool: web::Data<PgPool>,
    id: web::Path<OrganizationId>,
) -> Result<impl Responder, AuthError> {
    let org = service::restore_org(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(org))
}

/// Purpose: Get organization hierarchy
/// Inputs: pool, organization ID
/// Output: HTTP 200 with organization hierarchy
/// Errors: 500 Internal Server Error
pub async fn get_hierarchy(
    pool: web::Data<PgPool>,
    id: web::Path<OrganizationId>,
) -> Result<impl Responder, AuthError> {
    let hierarchy = service::get_hierarchy(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(hierarchy))
}

/// Purpose: List organizations for user
/// Inputs: pool, user ID
/// Output: HTTP 200 with list of organizations
/// Errors: 500 Internal Server Error
pub async fn list_orgs_for_user(
    pool: web::Data<PgPool>,
    user_id: web::Path<Uuid>,
) -> Result<impl Responder, AuthError> {
    let orgs = service::list_orgs_for_user(&pool, user_id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(orgs))
}

/// Purpose: Configure organization routes
/// Inputs: service config
/// Output: Configured routes
/// Errors: None
pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/orgs")
            .service(
                web::resource("")
                    .route(
                        web::get()
                            .to(list_orgs)
                            .wrap(PermissionGuard::new(PermissionKey::OrgView)),
                    )
                    .route(
                        // Permission check moved to handler or allowed for root creation
                        web::post().to(create_org),
                    ),
            )
            .service(
                web::resource("/{id}")
                    .route(
                        web::get()
                            .to(get_org)
                            .wrap(PermissionGuard::new(PermissionKey::OrgView)),
                    )
                    .route(
                        web::patch()
                            .to(update_org)
                            .wrap(PermissionGuard::new(PermissionKey::OrgManage)),
                    )
                    .route(
                        web::delete()
                            .to(delete_org)
                            .wrap(PermissionGuard::new(PermissionKey::OrgManage)),
                    ),
            )
            .service(
                web::resource("/{id}/users").route(
                    web::get()
                        .to(list_users_for_org)
                        .wrap(PermissionGuard::new(PermissionKey::OrgView)),
                ),
            )
            .service(
                web::resource("/users/{user_id}").route(
                    web::get()
                        .to(list_orgs_for_user)
                        .wrap(PermissionGuard::new(PermissionKey::OrgView)),
                ),
            )
            .service(
                web::resource("/{id}/hierarchy").route(
                    web::get()
                        .to(get_hierarchy)
                        .wrap(PermissionGuard::new(PermissionKey::OrgView)),
                ),
            )
            .service(
                web::resource("/{id}/users/{user_id}")
                    .route(
                        web::post()
                            .to(assign_user)
                            .wrap(PermissionGuard::new(PermissionKey::OrgManage)),
                    )
                    .route(
                        web::delete()
                            .to(unassign_user)
                            .wrap(PermissionGuard::new(PermissionKey::OrgManage)),
                    ),
            )
            .service(
                web::resource("/{id}/restore").route(
                    web::post()
                        .to(restore_org)
                        .wrap(PermissionGuard::new(PermissionKey::OrgManage)),
                ),
            ),
    );
}
