use super::models::{CreateProductRequest, ListProductsQuery, UpdateProductRequest};
use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::ProductId;
use crate::common::validation::{ValidatedJson, ValidatedQuery};
use actix_web::{HttpResponse, Responder, web};
use sqlx::PgPool;

pub async fn create_product(
    pool: web::Data<PgPool>,
    req: ValidatedJson<CreateProductRequest>,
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

pub async fn list_products(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ListProductsQuery>,
) -> Result<impl Responder, AuthError> {
    let query = query.into_inner();
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = query.offset.unwrap_or(0).max(0);

    let (products, total) = service::list_products(
        &pool,
        query.category,
        query.search.clone(),
        Some(limit),
        Some(offset),
    )
    .await
    .map_err(AuthError::DatabaseError)?;

    let response = crate::common::models::PaginatedResponse {
        data: products,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

pub async fn update_product(
    pool: web::Data<PgPool>,
    id: web::Path<ProductId>,
    req: ValidatedJson<UpdateProductRequest>,
) -> Result<impl Responder, AuthError> {
    let req = req.into_inner();
    let product = service::update_product(
        &pool,
        id.into_inner(),
        req.name.clone(),
        req.category,
        req.description.clone(),
        req.base_price,
        req.tax_percentage,
        req.threshold,
        req.warning_percentage,
        req.danger_percentage,
        req.brand_name.clone(),
        req.dimensions.clone(),
        req.filled_weight,
        req.warranty_months,
        req.grace_months,
    )
    .await
    .map_err(AuthError::DatabaseError)?;

    Ok(HttpResponse::Ok().json(product))
}

pub async fn delete_product(
    pool: web::Data<PgPool>,
    id: web::Path<ProductId>,
) -> Result<impl Responder, AuthError> {
    service::delete_product(&pool, id.into_inner())
        .await
        .map_err(AuthError::DatabaseError)?;

    Ok(HttpResponse::NoContent().finish())
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/products")
            // Read operations - require CatalogRead
            .service(
                web::resource("")
                    .route(web::get().to(list_products))
                    .wrap(PermissionGuard::new(PermissionKey::CatalogRead)),
            )
            .service(
                web::resource("/{id}")
                    .route(web::get().to(get_product))
                    .wrap(PermissionGuard::new(PermissionKey::CatalogRead)),
            )
            // Write operations - require CatalogWrite
            .service(
                web::resource("")
                    .route(web::post().to(create_product))
                    .wrap(PermissionGuard::new(PermissionKey::CatalogWrite)),
            )
            .service(
                web::resource("/{id}")
                    .route(web::patch().to(update_product))
                    .wrap(PermissionGuard::new(PermissionKey::CatalogWrite)),
            )
            // Delete operations - require CatalogDelete
            .service(
                web::resource("/{id}")
                    .route(web::delete().to(delete_product))
                    .wrap(PermissionGuard::new(PermissionKey::CatalogDelete)),
            ),
    );
}
