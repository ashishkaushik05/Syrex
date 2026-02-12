use super::models::{CreateOutletRequest, ListOutletsQuery, UpdateOutletRequest};
use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::OutletId;
use crate::common::validation::{ValidatedJson, ValidatedQuery};
use actix_web::{HttpResponse, Responder, web};
use sqlx::PgPool;

pub async fn create_outlet(
    pool: web::Data<PgPool>,
    req: ValidatedJson<CreateOutletRequest>,
) -> Result<impl Responder, AuthError> {
    let outlet = service::create_outlet(&pool, req.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Created().json(outlet))
}

pub async fn get_outlet(
    pool: web::Data<PgPool>,
    id: web::Path<OutletId>,
) -> Result<impl Responder, AuthError> {
    let outlet = service::get_outlet(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    match outlet {
        Some(o) => Ok(HttpResponse::Ok().json(o)),
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

pub async fn list_outlets(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ListOutletsQuery>,
) -> Result<impl Responder, AuthError> {
    let query = query.into_inner();
    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    let (outlets, total) = service::list_outlets(
        &pool,
        query.limit,
        query.offset,
        query.include_deleted.unwrap_or(false),
        query.search,
    )
    .await
    .map_err(|e| -> AuthError { e.into() })?;

    let response = crate::common::models::PaginatedResponse {
        data: outlets,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

pub async fn update_outlet(
    pool: web::Data<PgPool>,
    id: web::Path<OutletId>,
    req: ValidatedJson<UpdateOutletRequest>,
) -> Result<impl Responder, AuthError> {
    let outlet = service::update_outlet(&pool, id.into_inner(), req.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(outlet))
}

pub async fn delete_outlet(
    pool: web::Data<PgPool>,
    id: web::Path<OutletId>,
) -> Result<impl Responder, AuthError> {
    service::delete_outlet(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn restore_outlet(
    pool: web::Data<PgPool>,
    id: web::Path<OutletId>,
) -> Result<impl Responder, AuthError> {
    service::restore_outlet(&pool, id.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::NoContent().finish())
}

pub async fn batch_update(
    pool: web::Data<PgPool>,
    req: ValidatedJson<super::models::BatchUpdateOutletRequest>,
) -> Result<impl Responder, AuthError> {
    let outlets = service::batch_update_outlets(&pool, req.into_inner())
        .await
        .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(outlets))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/outlets")
            // Root operations: List (GET) and Create (POST)
            .service(
                web::resource("")
                    .route(
                        web::get()
                            .to(list_outlets)
                            .wrap(PermissionGuard::new(PermissionKey::OutletRead)),
                    )
                    .route(
                        web::post()
                            .to(create_outlet)
                            .wrap(PermissionGuard::new(PermissionKey::OutletWrite)),
                    ),
            )
            // Batch operations
            .service(
                web::resource("/batch/update").route(
                    web::patch()
                        .to(batch_update)
                        .wrap(PermissionGuard::new(PermissionKey::OutletWrite)),
                ),
            )
            // Item operations: Get, Update, Delete, Restore
            .service(
                web::resource("/{id}")
                    .route(
                        web::get()
                            .to(get_outlet)
                            .wrap(PermissionGuard::new(PermissionKey::OutletRead)),
                    )
                    .route(
                        web::patch()
                            .to(update_outlet)
                            .wrap(PermissionGuard::new(PermissionKey::OutletWrite)),
                    )
                    .route(
                        web::delete()
                            .to(delete_outlet)
                            .wrap(PermissionGuard::new(PermissionKey::OutletDelete)),
                    ),
            )
            .service(
                web::resource("/{id}/restore").route(
                    web::post()
                        .to(restore_outlet)
                        .wrap(PermissionGuard::new(PermissionKey::OutletWrite)),
                ),
            ),
    );
}
