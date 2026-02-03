use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::{AuditEntityType, OrganizationId, UserId};
use actix_web::{HttpResponse, web};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn list_by_entity(
    pool: web::Data<PgPool>,
    path: web::Path<(AuditEntityType, Uuid)>,
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, AuthError> {
    let (entity_type, entity_id) = path.into_inner();
    let logs = service::list_by_entity(&pool, entity_type, entity_id, query.limit, query.offset)
        .await
        .map_err(AuthError::DatabaseError)?;
    Ok(HttpResponse::Ok().json(logs))
}

pub async fn list_by_org(
    pool: web::Data<PgPool>,
    path: web::Path<OrganizationId>,
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, AuthError> {
    let org_id = path.into_inner();
    let logs = service::list_by_org(&pool, org_id, query.limit, query.offset)
        .await
        .map_err(AuthError::DatabaseError)?;
    Ok(HttpResponse::Ok().json(logs))
}

pub async fn list_by_user(
    pool: web::Data<PgPool>,
    path: web::Path<UserId>,
    query: web::Query<crate::common::models::PaginationParams>,
) -> Result<HttpResponse, AuthError> {
    let user_id = path.into_inner();
    let logs = service::list_by_user(&pool, user_id, query.limit, query.offset)
        .await
        .map_err(AuthError::DatabaseError)?;
    Ok(HttpResponse::Ok().json(logs))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/audit")
            // All audit operations are read-only and require AuditView
            .service(
                web::resource("/entity/{type}/{id}")
                    .route(web::get().to(list_by_entity))
                    .wrap(PermissionGuard::new(PermissionKey::AuditView)),
            )
            .service(
                web::resource("/org/{id}")
                    .route(web::get().to(list_by_org))
                    .wrap(PermissionGuard::new(PermissionKey::AuditView)),
            )
            .service(
                web::resource("/user/{id}")
                    .route(web::get().to(list_by_user))
                    .wrap(PermissionGuard::new(PermissionKey::AuditView)),
            ),
    );
}
