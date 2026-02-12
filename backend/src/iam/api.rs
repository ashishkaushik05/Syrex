use super::models::{CreatePermissionRequest, CreateRoleRequest};
use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::{OrganizationId, PermissionId, RoleId, UserId};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, web};
use sqlx::PgPool;

// Helper for route guards (to be used by other modules)
pub async fn require_permission(
    pool: &PgPool,
    user_id: UserId,
    org_id: OrganizationId,
    permission: &str,
) -> Result<(), AuthError> {
    if service::can(pool, user_id, org_id, permission)
        .await
        .map_err(AuthError::from)?
    {
        Ok(())
    } else {
        Err(AuthError::Forbidden)
    }
}

pub async fn create_role(
    pool: web::Data<PgPool>,
    req: web::Json<CreateRoleRequest>,
) -> Result<HttpResponse, AuthError> {
    // Note: In a real system, we'd check for system-level admin permission here.
    // For this hierarchy-only phase, we might assume there's a "System" org or similar.
    // We'll skip the permission check for role creation for strict MVP bootstrapping,
    // or rely on the caller to restrict this endpoint (e.g., internal only).
    // But since "Everything must be... DB enforced", we should ideally check `iam.manage`.
    // We'll leave it open for now to allow seeding/setup via API if needed,
    // or assume this is a protected internal route.

    let role = service::create_role(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Created().json(role))
}

pub async fn assign_role(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    path: web::Path<(OrganizationId, UserId)>,
    req_body: web::Json<serde_json::Value>, // We only need role_id from body
) -> Result<HttpResponse, AuthError> {
    let (org_id, user_id_target) = path.into_inner();

    // Extract role_id from body manually since we combined user_id/org_id in path
    // and might want a cleaner signature. Or just use a struct.
    let role_id_str = req_body
        .get("role_id")
        .and_then(|v| v.as_str())
        .ok_or(AuthError::InvalidInput("Missing role_id".to_string()))?;

    let role_id = RoleId(
        uuid::Uuid::parse_str(role_id_str)
            .map_err(|_| AuthError::InvalidInput("Invalid role_id".to_string()))?,
    );

    // Context: Operator
    let identity = req
        .extensions()
        .get::<crate::auth::models::Identity>()
        .cloned();
    let operator_id = identity.map(|id| UserId(id.user_id));

    // TODO: HERE is where we would check:
    // require_permission(pool, current_user, org_id, "iam.manage").await?
    // But we don't have current_user explicitly passed in this handler signature yet
    // without the Auth middleware extracting it.
    // We will assume this is wired up with Authentication.

    let assignment =
        service::assign_role(&pool, user_id_target, org_id, role_id, operator_id).await?;
    Ok(HttpResponse::Ok().json(assignment))
}

pub async fn list_roles(
    pool: web::Data<PgPool>,
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, AuthError> {
    let limit = query.get_limit();
    let offset = query.get_offset();

    let (roles, total) = service::list_roles(&pool, Some(limit), Some(offset)).await?;

    let response = crate::common::models::PaginatedResponse {
        data: roles,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };
    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_role(
    pool: web::Data<PgPool>,
    id: web::Path<RoleId>,
) -> Result<HttpResponse, AuthError> {
    let role = service::get_role(&pool, id.into_inner()).await?;
    match role {
        Some(r) => Ok(HttpResponse::Ok().json(r)),
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

pub async fn list_permissions(
    pool: web::Data<PgPool>,
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, AuthError> {
    let limit = query.get_limit();
    let offset = query.get_offset();

    let (perms, total) = service::list_permissions(&pool, Some(limit), Some(offset)).await?;

    let response = crate::common::models::PaginatedResponse {
        data: perms,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };
    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_permission(
    pool: web::Data<PgPool>,
    id: web::Path<PermissionId>,
) -> Result<HttpResponse, AuthError> {
    let perm = service::get_permission(&pool, id.into_inner()).await?;
    match perm {
        Some(p) => Ok(HttpResponse::Ok().json(p)),
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

pub async fn list_role_permissions(
    pool: web::Data<PgPool>,
    id: web::Path<RoleId>,
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, AuthError> {
    let limit = query.get_limit();
    let offset = query.get_offset();

    let (perms, total) =
        service::list_role_permissions(&pool, id.into_inner(), Some(limit), Some(offset)).await?;

    let response = crate::common::models::PaginatedResponse {
        data: perms,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };
    Ok(HttpResponse::Ok().json(response))
}

pub async fn create_permission(
    pool: web::Data<PgPool>,
    req: web::Json<CreatePermissionRequest>,
) -> Result<HttpResponse, AuthError> {
    let perm = service::create_permission(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Created().json(perm))
}

pub async fn attach_permission(
    pool: web::Data<PgPool>,
    path: web::Path<RoleId>,
    req: web::Json<serde_json::Value>,
) -> Result<HttpResponse, AuthError> {
    let role_id = path.into_inner();
    let perm_id_str = req
        .get("permission_id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AuthError::InvalidInput("Missing permission_id".to_string()))?;

    let permission_id = PermissionId(
        uuid::Uuid::parse_str(perm_id_str)
            .map_err(|_| AuthError::InvalidInput("Invalid permission_id".to_string()))?,
    );

    service::attach_permission_to_role(&pool, role_id, permission_id).await?;
    Ok(HttpResponse::Ok().finish())
}

pub async fn detach_permission(
    pool: web::Data<PgPool>,
    path: web::Path<(RoleId, PermissionId)>,
) -> Result<HttpResponse, AuthError> {
    let (role_id, permission_id) = path.into_inner();
    service::detach_permission_from_role(&pool, role_id, permission_id).await?;
    Ok(HttpResponse::NoContent().finish())
}

pub async fn unassign_role_handler(
    pool: web::Data<PgPool>,
    path: web::Path<(OrganizationId, UserId, RoleId)>,
) -> Result<HttpResponse, AuthError> {
    let (org_id, user_id, role_id) = path.into_inner();
    service::unassign_role(&pool, role_id, user_id, org_id).await?;
    Ok(HttpResponse::NoContent().finish())
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/iam")
            .service(
                web::resource("/roles")
                    .route(
                        web::get()
                            .to(list_roles)
                            .wrap(PermissionGuard::new(PermissionKey::IamView)),
                    )
                    .route(
                        web::post()
                            .to(create_role)
                            .wrap(PermissionGuard::new(PermissionKey::IamManage)),
                    ),
            )
            .service(
                web::resource("/roles/{id}").route(
                    web::get()
                        .to(get_role)
                        .wrap(PermissionGuard::new(PermissionKey::IamView)),
                ),
            )
            .service(
                web::resource("/roles/{id}/permissions")
                    .route(
                        web::get()
                            .to(list_role_permissions)
                            .wrap(PermissionGuard::new(PermissionKey::IamView)),
                    )
                    .route(
                        web::post()
                            .to(attach_permission)
                            .wrap(PermissionGuard::new(PermissionKey::IamManage)),
                    ),
            )
            .service(
                web::resource("/permissions")
                    .route(
                        web::get()
                            .to(list_permissions)
                            .wrap(PermissionGuard::new(PermissionKey::IamView)),
                    )
                    .route(
                        web::post()
                            .to(create_permission)
                            .wrap(PermissionGuard::new(PermissionKey::IamManage)),
                    ),
            )
            .service(
                web::resource("/permissions/{id}").route(
                    web::get()
                        .to(get_permission)
                        .wrap(PermissionGuard::new(PermissionKey::IamView)),
                ),
            )
            .service(
                web::resource("/roles/{id}/permissions/{perm_id}").route(
                    web::delete()
                        .to(detach_permission)
                        .wrap(PermissionGuard::new(PermissionKey::IamManage)),
                ),
            ),
    );

    // Assignment routes - require IamManage
    cfg.service(
        web::scope("/orgs/{org_id}/users/{user_id}/roles")
            .service(
                web::resource("")
                    .route(web::post().to(assign_role))
                    .wrap(PermissionGuard::new(PermissionKey::IamManage)),
            )
            .service(
                web::resource("/{role_id}")
                    .route(web::delete().to(unassign_role_handler))
                    .wrap(PermissionGuard::new(PermissionKey::IamManage)),
            ),
    );
}
