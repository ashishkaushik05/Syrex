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
    cfg.service(
        web::scope("/audit")
            .route("/entity/{type}/{id}", web::get().to(list_by_entity))
            .route("/org/{id}", web::get().to(list_by_org))
            .route("/user/{id}", web::get().to(list_by_user)),
    );
}
