use super::models::{CreateAssetRequest, SellAssetRequest, TransferAssetRequest};
use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::AssetId;
use actix_web::{HttpResponse, Responder, web};
use sqlx::PgPool;

pub async fn create_asset(
    pool: web::Data<PgPool>,
    req: web::Json<CreateAssetRequest>,
) -> Result<impl Responder, AuthError> {
    let asset = service::create_asset(&pool, req.into_inner())
        .await
        .map_err(AuthError::DatabaseError)?;

    Ok(HttpResponse::Ok().json(asset))
}

pub async fn get_asset(
    pool: web::Data<PgPool>,
    serial: web::Path<String>,
) -> Result<impl Responder, AuthError> {
    let asset = service::get_asset(&pool, &serial)
        .await
        .map_err(AuthError::DatabaseError)?;

    match asset {
        Some(a) => Ok(HttpResponse::Ok().json(a)),
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

pub async fn transfer_asset(
    pool: web::Data<PgPool>,
    id: web::Path<AssetId>,
    req: web::Json<TransferAssetRequest>,
) -> Result<impl Responder, AuthError> {
    let asset = service::transfer_asset(&pool, id.into_inner(), req.into_inner())
        .await
        .map_err(AuthError::DatabaseError)?;

    Ok(HttpResponse::Ok().json(asset))
}

pub async fn mark_sold(
    pool: web::Data<PgPool>,
    id: web::Path<AssetId>,
    req: web::Json<SellAssetRequest>,
) -> Result<impl Responder, AuthError> {
    let asset = service::mark_sold(&pool, id.into_inner(), req.into_inner())
        .await
        .map_err(AuthError::DatabaseError)?;

    Ok(HttpResponse::Ok().json(asset))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/assets")
            .route("", web::post().to(create_asset))
            .route("/{serial}", web::get().to(get_asset))
            .route("/{id}/transfer", web::post().to(transfer_asset))
            .route("/{id}/sold", web::post().to(mark_sold)),
    );
}
