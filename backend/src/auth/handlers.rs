use super::models::{Identity, UpdateProfileRequest};
use super::service;
use crate::auth::errors::AuthError;
use actix_web::{HttpMessage, HttpRequest, HttpResponse, Responder, web};
use sqlx::PgPool;

pub async fn get_me(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<impl Responder, AuthError> {
    let identity = req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or(AuthError::InvalidSession)?;

    let profile = service::get_profile(&pool, identity.user_id).await?;
    Ok(HttpResponse::Ok().json(profile))
}

pub async fn update_me(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    body: web::Json<UpdateProfileRequest>,
) -> Result<impl Responder, AuthError> {
    let identity = req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or(AuthError::InvalidSession)?;

    let profile = service::update_profile(&pool, identity.user_id, body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(profile))
}
