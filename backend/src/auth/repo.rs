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
        RETURNING id, phone, status, created_at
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
        SELECT id, phone, status, created_at, password_hash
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
                status: r.status,
                created_at: r.created_at,
            },
            secrecy::SecretString::new(r.password_hash),
        )
    }))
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

pub async fn get_session(pool: &PgPool, token: Uuid) -> Result<Option<Session>, AuthError> {
    let session = sqlx::query_as!(
        Session,
        r#"
        SELECT id, user_id, expires_at, created_at
        FROM sessions
        WHERE id = $1::uuid AND expires_at > NOW()
        "#,
        token
    )
    .fetch_optional(pool)
    .await?;

    Ok(session)
}

pub async fn delete_session(pool: &PgPool, token: Uuid) -> Result<(), AuthError> {
    sqlx::query!(r#"DELETE FROM sessions WHERE id = $1::uuid"#, token)
        .execute(pool)
        .await?;

    Ok(())
}
