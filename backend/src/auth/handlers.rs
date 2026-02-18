use super::models::{
    Identity, ListUsersQuery, LoginRequest, NewUser, UpdateProfileRequest, UpdateUserRequest,
};
use super::service;
use crate::auth::errors::AuthError;
use crate::common::validation::{ValidatedJson, ValidatedQuery};
use actix_web::cookie::time::Duration;
use actix_web::cookie::{Cookie, SameSite};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, Responder, error, web};
use sqlx::PgPool;

pub async fn register(
    pool: web::Data<PgPool>,
    new_user: ValidatedJson<NewUser>,
) -> Result<HttpResponse, AuthError> {
    service::register_user(&pool, new_user.into_inner()).await?;
    Ok(HttpResponse::Created().finish())
}

pub async fn login(
    pool: web::Data<PgPool>,
    creds: ValidatedJson<LoginRequest>,
) -> Result<HttpResponse, actix_web::error::Error> {
    let creds = creds.into_inner();
    let identifier = creds
        .phone
        .clone()
        .or(creds.email.clone())
        .unwrap_or_else(|| "unknown".to_string());
    tracing::debug!("Login attempt for: {}", identifier);

    let session = service::login(
        &pool,
        creds.phone.clone(),
        creds.email.clone(),
        &creds.password,
    )
    .await
    .map_err(|e| match e {
        AuthError::InvalidCredentials => {
            tracing::warn!("Invalid credentials for: {}", identifier);
            error::ErrorUnauthorized(e)
        }
        _ => {
            tracing::error!("Login error for {}: {:?}", identifier, e);
            error::ErrorInternalServerError(e)
        }
    })?;

    tracing::info!(
        "Successful login for: {}, session_id: {}",
        identifier,
        session.id
    );

    let cookie = Cookie::build("syrex_session", session.id.to_string())
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(cfg!(not(debug_assertions))) // Auto-detect: true in prod (release), false in dev
        .max_age(Duration::days(7))
        .finish();

    Ok(HttpResponse::Ok()
        .cookie(cookie)
        .json(serde_json::json!({ "status": "ok", "token": session.id.to_string() })))
}

pub async fn logout(pool: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse, AuthError> {
    if let Some(cookie) = req.cookie("syrex_session") {
        tracing::debug!("Logout attempt for session: {}", cookie.value());
        service::logout(&pool, cookie.value()).await?;
        tracing::info!("Successful logout for session: {}", cookie.value());
    } else {
        tracing::warn!("Logout attempt without session cookie");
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
        .get::<std::sync::Arc<Identity>>()
        .cloned()
        .ok_or(AuthError::InvalidSession)?;

    let profile = service::get_full_profile(&pool, identity.user_id).await?;
    Ok(HttpResponse::Ok().json(profile))
}

pub async fn update_me(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    body: ValidatedJson<UpdateProfileRequest>,
) -> Result<impl Responder, AuthError> {
    let identity = req
        .extensions()
        .get::<std::sync::Arc<Identity>>()
        .cloned()
        .ok_or(AuthError::InvalidSession)?;

    let profile = service::update_profile(&pool, identity.user_id, body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(profile))
}

/// List all users with search and pagination
pub async fn list_users(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ListUsersQuery>,
) -> Result<impl Responder, AuthError> {
    let query = query.into_inner();
    let (users, total) =
        service::list_users(&pool, query.search.clone(), query.limit, query.offset).await?;

    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    let response = crate::common::models::PaginatedResponse {
        data: users,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

/// Get user by ID (admin operation)
pub async fn get_user_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<uuid::Uuid>,
) -> Result<impl Responder, AuthError> {
    let user = service::get_user_by_id(&pool, id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(user))
}

/// Admin update user
pub async fn update_user_admin(
    pool: web::Data<PgPool>,
    id: web::Path<uuid::Uuid>,
    body: ValidatedJson<UpdateUserRequest>,
) -> Result<impl Responder, AuthError> {
    let body = body.into_inner();
    let user = service::update_user_admin(
        &pool,
        id.into_inner(),
        body.name.clone(),
        body.email.clone(),
        body.avatar_url.clone(),
        body.status.clone(),
    )
    .await?;

    Ok(HttpResponse::Ok().json(user))
}

/// Delete user (soft delete)
pub async fn delete_user(
    pool: web::Data<PgPool>,
    id: web::Path<uuid::Uuid>,
) -> Result<impl Responder, AuthError> {
    service::delete_user(&pool, id.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}

/// Refresh session (extend expiry)
pub async fn refresh_session(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, AuthError> {
    if let Some(cookie) = req.cookie("syrex_session") {
        let session = service::renew_session(&pool, cookie.value()).await?;

        let cookie = Cookie::build("syrex_session", session.id.to_string())
            .path("/")
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(cfg!(not(debug_assertions)))
            .max_age(Duration::days(7))
            .finish();

        Ok(HttpResponse::Ok()
            .cookie(cookie)
            .json(serde_json::json!({ "status": "refreshed" })))
    } else {
        Err(AuthError::InvalidSession)
    }
}

/// List active sessions for current user
pub async fn list_sessions(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<impl Responder, AuthError> {
    let identity = req
        .extensions()
        .get::<std::sync::Arc<Identity>>()
        .cloned()
        .ok_or(AuthError::InvalidSession)?;

    let sessions = service::list_sessions(&pool, identity.user_id).await?;
    Ok(HttpResponse::Ok().json(sessions))
}

/// Revoke a specific session
pub async fn revoke_session(
    pool: web::Data<PgPool>,
    id: web::Path<String>,
    req: HttpRequest,
) -> Result<impl Responder, AuthError> {
    let identity = req
        .extensions()
        .get::<std::sync::Arc<Identity>>()
        .cloned()
        .ok_or(AuthError::InvalidSession)?;

    let token = id.into_inner();

    // Verify ownership
    if let Some((session, _)) = service::verify_session(&pool, &token).await?
        && session.user_id == identity.user_id
    {
        service::revoke_session(&pool, &token).await?;
        return Ok(HttpResponse::NoContent().finish());
    }

    // Check if user is admin (optional, for now strictly own sessions)
    // If not found or not owned:
    // If not found or not owned:
    Err(AuthError::Forbidden)
}

pub async fn batch_assign(
    pool: web::Data<PgPool>,
    req: ValidatedJson<super::models::BatchAssignRequest>,
) -> Result<impl Responder, AuthError> {
    service::batch_assign_users(&pool, req.into_inner()).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({ "status": "success" })))
}
