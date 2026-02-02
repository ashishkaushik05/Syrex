use super::errors::WarrantyError;
use super::models::{CreateWarrantyRequest, TransitionWarrantyRequest};
use super::service;
use crate::auth::models::Identity;
use crate::business::metadata::{UserId, WarrantyId};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, web};
use sqlx::PgPool;

pub async fn create(
    pool: web::Data<PgPool>,
    req: web::Json<CreateWarrantyRequest>,
) -> Result<HttpResponse, WarrantyError> {
    let warranty = service::create_warranty(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Created().json(warranty))
}

pub async fn list(
    pool: web::Data<PgPool>,
    query: web::Query<super::models::ListWarrantiesQuery>,
) -> Result<HttpResponse, WarrantyError> {
    let limit = query.limit.unwrap_or(20);
    let offset = query.offset.unwrap_or(0);
    let list =
        service::list_warranties(&pool, limit, offset, query.outlet_id, query.asset_id).await?;
    Ok(HttpResponse::Ok().json(list))
}

pub async fn get(
    pool: web::Data<PgPool>,
    id: web::Path<WarrantyId>,
) -> Result<HttpResponse, WarrantyError> {
    let warranty = service::get_warranty(&pool, id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(warranty))
}

pub async fn transition(
    pool: web::Data<PgPool>,
    id: web::Path<WarrantyId>,
    req_body: web::Json<TransitionWarrantyRequest>,
    req: HttpRequest,
) -> Result<HttpResponse, WarrantyError> {
    let identity = req.extensions().get::<Identity>().cloned();
    let actor = identity.map(|i| UserId(i.user_id));

    let warranty =
        service::transition(&pool, id.into_inner(), req_body.into_inner(), actor).await?;

    Ok(HttpResponse::Ok().json(warranty))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1/warranties")
            .route("", web::post().to(create))
            .route("", web::get().to(list))
            .route("/{id}", web::get().to(get))
            .route("/{id}/transition", web::post().to(transition)),
    );
}
