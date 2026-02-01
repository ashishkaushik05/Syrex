use super::models::CreateProductRequest;
use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::ProductId;
use actix_web::{HttpResponse, Responder, web};
use sqlx::PgPool;

pub async fn create_product(
    pool: web::Data<PgPool>,
    req: web::Json<CreateProductRequest>,
) -> Result<impl Responder, AuthError> {
    let product = service::create_product(&pool, req.into_inner())
        .await
        .map_err(AuthError::DatabaseError)?;

    Ok(HttpResponse::Ok().json(product))
}

pub async fn get_product(
    pool: web::Data<PgPool>,
    id: web::Path<ProductId>,
) -> Result<impl Responder, AuthError> {
    let product = service::get_product(&pool, id.into_inner())
        .await
        .map_err(AuthError::DatabaseError)?;

    match product {
        Some(p) => Ok(HttpResponse::Ok().json(p)),
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

pub async fn list_products(pool: web::Data<PgPool>) -> Result<impl Responder, AuthError> {
    let products = service::list_products(&pool)
        .await
        .map_err(AuthError::DatabaseError)?;

    Ok(HttpResponse::Ok().json(products))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/products")
            .route("", web::post().to(create_product))
            .route("", web::get().to(list_products))
            .route("/{id}", web::get().to(get_product)),
    );
}
