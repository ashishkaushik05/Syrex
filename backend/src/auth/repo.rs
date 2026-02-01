use super::errors::AuthError;
use super::models::{Session, User};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_user(
    pool: &PgPool,
    phone: &str,
    password_hash: &str,
) -> Result<User, AuthError> {
    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (phone, password_hash, status)
        VALUES ($1, $2, 'active')
        RETURNING id, phone, name, email, avatar_url, status, created_at
        "#,
        phone,
        password_hash
    )
    .fetch_one(pool)
    .await
    .map_err(|e| {
        if e.as_database_error()
            .map_or(false, |db_err| db_err.is_unique_violation())
        {
            AuthError::UserAlreadyExists
        } else {
            AuthError::DatabaseError(e)
        }
    })?;

    Ok(user)
}

pub async fn get_user_by_phone(
    pool: &PgPool,
    phone: &str,
) -> Result<Option<(User, secrecy::SecretString)>, AuthError> {
    // Returns (User, password_hash)
    // We purposefully split the model from the auth secret
    let result = sqlx::query!(
        r#"
        SELECT id, phone, name, email, avatar_url, status, created_at, password_hash
        FROM users
        WHERE phone = $1
        "#,
        phone
    )
    .fetch_optional(pool)
    .await?;

    Ok(result.map(|r| {
        (
            User {
                id: r.id,
                phone: r.phone,
                name: r.name,
                email: r.email,
                avatar_url: r.avatar_url,
                status: r.status,
                created_at: r.created_at,
            },
            secrecy::SecretString::new(r.password_hash),
        )
    }))
}

pub async fn get_user_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, AuthError> {
    let user = sqlx::query_as!(
        User,
        r#"
        SELECT id, phone, name, email, avatar_url, status, created_at
        FROM users
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

pub async fn update_user_profile(
    pool: &PgPool,
    id: Uuid,
    name: Option<String>,
    email: Option<String>,
    avatar_url: Option<String>,
) -> Result<User, AuthError> {
    let user = sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET name = $1, email = $2, avatar_url = $3
        WHERE id = $4
        RETURNING id, phone, name, email, avatar_url, status, created_at
        "#,
        name,
        email,
        avatar_url,
        id
    )
    .fetch_one(pool)
    .await
    .map_err(|e| {
        if e.as_database_error()
            .map_or(false, |db_err| db_err.is_unique_violation())
        {
            // Likely email collision
            AuthError::UserAlreadyExists
        } else {
            AuthError::DatabaseError(e)
        }
    })?;

    Ok(user)
}

pub async fn create_session(
    pool: &PgPool,
    user_id: Uuid,
    token: Uuid,
    expires_at: DateTime<Utc>,
) -> Result<Session, AuthError> {
    let session = sqlx::query_as!(
        Session,
        r#"
        INSERT INTO sessions (id, user_id, expires_at)
        VALUES ($1::uuid, $2, $3)
        RETURNING id, user_id, expires_at, created_at
        "#,
        token,
        user_id,
        expires_at
    )
    .fetch_one(pool)
    .await?;

    Ok(session)
}

pub async fn get_session(pool: &PgPool, token: Uuid) -> Result<Option<(Session, User)>, AuthError> {
    let result = sqlx::query!(
        r#"
        SELECT
            s.id as s_id,
            s.user_id as s_user_id,
            s.expires_at as s_expires_at,
            s.created_at as s_created_at,
            u.id as u_id,
            u.phone as u_phone,
            u.name as u_name,
            u.email as u_email,
            u.avatar_url as u_avatar_url,
            u.status as u_status,
            u.created_at as u_created_at
        FROM sessions s
        JOIN users u ON s.user_id = u.id
        WHERE s.id = $1::uuid AND s.expires_at > NOW() AND u.status = 'active'
        "#,
        token
    )
    .fetch_optional(pool)
    .await?;

    Ok(result.map(|r| {
        (
            Session {
                id: r.s_id,
                user_id: r.s_user_id,
                expires_at: r.s_expires_at,
                created_at: r.s_created_at,
            },
            User {
                id: r.u_id,
                phone: r.u_phone,
                name: r.u_name,
                email: r.u_email,
                avatar_url: r.u_avatar_url,
                status: r.u_status,
                created_at: r.u_created_at,
            },
        )
    }))
}

pub async fn delete_session(pool: &PgPool, token: Uuid) -> Result<(), AuthError> {
    sqlx::query!(r#"DELETE FROM sessions WHERE id = $1::uuid"#, token)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn delete_sessions_by_user(pool: &PgPool, user_id: Uuid) -> Result<(), AuthError> {
    sqlx::query!(r#"DELETE FROM sessions WHERE user_id = $1"#, user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_expired_sessions(pool: &PgPool) -> Result<u64, AuthError> {
    let result = sqlx::query!(r#"DELETE FROM sessions WHERE expires_at <= NOW()"#)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}
