use super::errors::AuthError;
use super::models::{NewUser, Session, UpdateProfileRequest, User, UserProfile};
use super::repo;
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use chrono::{Duration, Utc};
use secrecy::ExposeSecret;
use sqlx::PgPool;
use uuid::Uuid;

const SESSION_LENGTH_DAYS: i64 = 7;

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AuthError::HashError(e.to_string()))
}

fn verify_password(password: &str, password_hash: &str) -> bool {
    let argon2 = Argon2::default();
    let parsed_hash = match PasswordHash::new(password_hash) {
        Ok(h) => h,
        Err(_) => return false,
    };
    argon2
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

fn generate_session_token() -> Uuid {
    Uuid::new_v4()
}

pub async fn register_user(pool: &PgPool, new_user: NewUser) -> Result<User, AuthError> {
    let password_hash = hash_password(new_user.password.expose_secret())?;
    repo::create_user(pool, &new_user.phone, &password_hash).await
}

pub async fn login(pool: &PgPool, phone: &str, password: &str) -> Result<Session, AuthError> {
    let (user, stored_hash) = repo::get_user_by_phone(pool, phone)
        .await?
        .ok_or(AuthError::InvalidCredentials)?;

    if !verify_password(password, stored_hash.expose_secret()) {
        return Err(AuthError::InvalidCredentials);
    }

    if user.status != "active" {
        return Err(AuthError::InvalidCredentials); // Or explicit suspended error
    }

    // 1. Session Rotation: Invalidate all existing sessions for this user
    // This enforces "single active session" policy and prevents fixation
    repo::delete_sessions_by_user(pool, user.id).await?;

    let token = generate_session_token();
    let expires_at = Utc::now() + Duration::days(SESSION_LENGTH_DAYS);

    repo::create_session(pool, user.id, token, expires_at).await
}

pub async fn cleanup_sessions(pool: &PgPool) -> Result<(), AuthError> {
    let count = repo::delete_expired_sessions(pool).await?;
    if count > 0 {
        tracing::info!("Cleaned up {} expired sessions", count);
    }
    Ok(())
}

pub async fn verify_session(
    pool: &PgPool,
    token: &str,
) -> Result<Option<(Session, User)>, AuthError> {
    let token_uuid = Uuid::parse_str(token).map_err(|_| AuthError::InvalidSession)?;
    repo::get_session(pool, token_uuid).await
}

pub async fn logout(pool: &PgPool, token: &str) -> Result<(), AuthError> {
    if let Ok(token_uuid) = Uuid::parse_str(token) {
        repo::delete_session(pool, token_uuid).await?;
    }
    Ok(())
}
pub async fn get_profile(pool: &PgPool, user_id: Uuid) -> Result<UserProfile, AuthError> {
    let user = repo::get_user_by_id(pool, user_id)
        .await?
        .ok_or(AuthError::InvalidCredentials)?; // Or a Not Found error, but creds usually implies user context
    Ok(user.into())
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: Uuid,
    req: UpdateProfileRequest,
) -> Result<UserProfile, AuthError> {
    // 1. Fetch current user to manage partial updates
    let current_user = repo::get_user_by_id(pool, user_id)
        .await?
        .ok_or(AuthError::InvalidCredentials)?;

    // 2. Merge changes
    // If req field is Some, use it. Else use current.
    let name = req.name.or(current_user.name);
    let email = req.email.or(current_user.email);
    let avatar_url = req.avatar_url.or(current_user.avatar_url);

    // 3. Update DB
    let updated_user = repo::update_user_profile(pool, user_id, name, email, avatar_url).await?;

    Ok(updated_user.into())
}
