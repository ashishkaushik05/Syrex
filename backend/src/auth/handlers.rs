use super::models::{Identity, LoginRequest, NewUser, UpdateProfileRequest};
use super::service;
use crate::auth::errors::AuthError;
use actix_web::cookie::time::Duration;
use actix_web::cookie::{Cookie, SameSite};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, Responder, error, web};
use secrecy::ExposeSecret;
use sqlx::PgPool;

pub async fn register(
    pool: web::Data<PgPool>,
    new_user: web::Json<NewUser>,
) -> Result<HttpResponse, AuthError> {
    service::register_user(&pool, new_user.into_inner()).await?;
    Ok(HttpResponse::Created().finish())
}

pub async fn login(
    pool: web::Data<PgPool>,
    creds: web::Json<LoginRequest>,
) -> Result<HttpResponse, actix_web::error::Error> {
    let session = service::login(&pool, &creds.phone, creds.password.expose_secret())
        .await
        .map_err(|e| match e {
            AuthError::InvalidCredentials => error::ErrorUnauthorized(e),
            _ => error::ErrorInternalServerError(e),
        })?;

    let cookie = Cookie::build("syrex_session", session.id.to_string())
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(cfg!(not(debug_assertions))) // Auto-detect: true in prod (release), false in dev
        .max_age(Duration::days(7))
        .finish();

    Ok(HttpResponse::Ok()
        .cookie(cookie)
        .json(serde_json::json!({ "status": "ok" })))
}

pub async fn logout(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, AuthError> {
    if let Some(cookie) = req.cookie("syrex_session") {
        service::logout(&pool, cookie.value()).await?;
    }

    let cookie = Cookie::build("syrex_session", "")
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(Duration::seconds(0))
        .finish();

    Ok(HttpResponse::Ok().cookie(cookie).finish())
}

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
