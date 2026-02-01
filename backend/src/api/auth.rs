use crate::auth::{
    errors::AuthError,
    models::{LoginRequest, NewUser},
    service,
};
use actix_web::{HttpResponse, cookie::Cookie, cookie::time::Duration, error, web};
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
        .secure(false) // Set to true in prod with HTTPS
        .max_age(actix_web::cookie::time::Duration::days(7))
        .finish();

    Ok(HttpResponse::Ok()
        .cookie(cookie)
        .json(serde_json::json!({ "status": "ok" }))) // Minimal response
}

pub async fn logout(
    pool: web::Data<PgPool>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AuthError> {
    if let Some(cookie) = req.cookie("syrex_session") {
        service::logout(&pool, cookie.value()).await?;
    }

    let cookie = Cookie::build("syrex_session", "")
        .path("/")
        .http_only(true)
        .max_age(Duration::seconds(0))
        .finish();

    Ok(HttpResponse::Ok().cookie(cookie).finish())
}
