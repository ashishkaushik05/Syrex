use super::models::{CreateOutletRequest, ListOutletsQuery, UpdateOutletRequest};
use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::OutletId;
use actix_web::{HttpResponse, Responder, web};
use sqlx::PgPool;

pub async fn create_outlet(
    pool: web::Data<PgPool>,
    req: web::Json<CreateOutletRequest>,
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
    query: web::Query<ListOutletsQuery>,
) -> Result<impl Responder, AuthError> {
    let outlets = service::list_outlets(
        &pool,
        query.limit,
        query.offset,
        query.include_deleted.unwrap_or(false),
    )
    .await
    .map_err(|e| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(outlets))
}

pub async fn update_outlet(
    pool: web::Data<PgPool>,
    id: web::Path<OutletId>,
    req: web::Json<UpdateOutletRequest>,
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

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/outlets")
            // Read operations - require OutletRead
            .service(
                web::resource("")
                    .route(web::get().to(list_outlets))
                    .wrap(PermissionGuard::new(PermissionKey::OutletRead)),
            )
            .service(
                web::resource("/{id}")
                    .route(web::get().to(get_outlet))
                    .wrap(PermissionGuard::new(PermissionKey::OutletRead)),
            )
            // Write operations - require OutletWrite
            .service(
                web::resource("")
                    .route(web::post().to(create_outlet))
                    .wrap(PermissionGuard::new(PermissionKey::OutletWrite)),
            )
            .service(
                web::resource("/{id}")
                    .route(web::patch().to(update_outlet))
                    .wrap(PermissionGuard::new(PermissionKey::OutletWrite)),
            )
            .service(
                web::resource("/{id}/restore")
                    .route(web::post().to(restore_outlet))
                    .wrap(PermissionGuard::new(PermissionKey::OutletWrite)),
            )
            // Delete operations - require OutletDelete
            .service(
                web::resource("/{id}")
                    .route(web::delete().to(delete_outlet))
                    .wrap(PermissionGuard::new(PermissionKey::OutletDelete)),
            ),
    );
}
