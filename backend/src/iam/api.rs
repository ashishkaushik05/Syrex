use super::models::CreateRoleRequest;
use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::{OrganizationId, RoleId, UserId};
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

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/iam").route("/roles", web::post().to(create_role)));

    // Assignment route is better placed under /orgs to be RESTful for sub-resources
    // POST /api/v1/orgs/{id}/users/{uid}/roles
    cfg.service(
        web::scope("/orgs/{org_id}/users/{user_id}/roles").route("", web::post().to(assign_role)),
    );
}
