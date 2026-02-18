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
            .is_some_and(|db_err| db_err.is_unique_violation())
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

pub async fn get_user_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<Option<(User, secrecy::SecretString)>, AuthError> {
    let result = sqlx::query!(
        r#"
        SELECT id, phone, name, email, avatar_url, status, created_at, password_hash
        FROM users
        WHERE email = $1
        "#,
        email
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
            .is_some_and(|db_err| db_err.is_unique_violation())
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
            s.id as session_id, s.user_id, s.expires_at, s.created_at as session_created_at,
            u.id as user_id_check, u.phone, u.name, u.email, u.avatar_url, u.status, u.created_at as user_created_at
        FROM sessions s
        JOIN users u ON s.user_id = u.id
        WHERE s.id = $1::uuid AND s.expires_at > NOW()
        "#,
        token
    )
    .fetch_optional(pool)
    .await?;

    Ok(result.map(|r| {
        (
            Session {
                id: r.session_id,
                user_id: r.user_id,
                expires_at: r.expires_at,
                created_at: r.session_created_at,
            },
            User {
                id: r.user_id, // Trust the join
                phone: r.phone,
                name: r.name,
                email: r.email,
                avatar_url: r.avatar_url,
                status: r.status,
                created_at: r.user_created_at,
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

/// List users with optional search and pagination
pub async fn list_users(
    pool: &PgPool,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<User>, i64), AuthError> {
    let search_pattern = search.map(|s| format!("%{}%", s));

    // Get total count
    let total = if let Some(ref pattern) = search_pattern {
        sqlx::query_scalar!(
            r#"SELECT COUNT(*) as "count!" FROM users WHERE phone ILIKE $1 OR name ILIKE $1"#,
            pattern
        )
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_scalar!(r#"SELECT COUNT(*) as "count!" FROM users"#)
            .fetch_one(pool)
            .await?
    };

    // Get paginated results
    let users = if let Some(ref pattern) = search_pattern {
        sqlx::query_as!(
            User,
            r#"
            SELECT id, phone, name, email, avatar_url, status, created_at
            FROM users
            WHERE phone ILIKE $1 OR name ILIKE $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            pattern,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as!(
            User,
            r#"
            SELECT id, phone, name, email, avatar_url, status, created_at
            FROM users
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?
    };

    Ok((users, total))
}

/// Admin update user (can update status)
pub async fn update_user_admin(
    pool: &PgPool,
    id: Uuid,
    name: Option<String>,
    email: Option<String>,
    avatar_url: Option<String>,
    status: Option<String>,
) -> Result<User, AuthError> {
    // Build dynamic update query
    let user = sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET 
            name = COALESCE($1, name),
            email = COALESCE($2, email),
            avatar_url = COALESCE($3, avatar_url),
            status = COALESCE($4, status)
        WHERE id = $5
        RETURNING id, phone, name, email, avatar_url, status, created_at
        "#,
        name,
        email,
        avatar_url,
        status,
        id
    )
    .fetch_one(pool)
    .await
    .map_err(|e| {
        if e.as_database_error()
            .is_some_and(|db_err| db_err.is_unique_violation())
        {
            AuthError::UserAlreadyExists
        } else {
            AuthError::DatabaseError(e)
        }
    })?;

    Ok(user)
}

/// Soft delete user by setting status to 'deleted'
pub async fn delete_user(pool: &PgPool, id: Uuid) -> Result<(), AuthError> {
    sqlx::query!(r#"UPDATE users SET status = 'deleted' WHERE id = $1"#, id)
        .execute(pool)
        .await?;

    // Also delete all sessions for this user
    delete_sessions_by_user(pool, id).await?;

    Ok(())
}

pub async fn list_sessions_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<Session>, AuthError> {
    let sessions = sqlx::query_as!(
        Session,
        r#"
        SELECT id, user_id, expires_at, created_at
        FROM sessions
        WHERE user_id = $1 AND expires_at > NOW()
        ORDER BY created_at DESC
        "#,
        user_id
    )
    .fetch_all(pool)
    .await?;
    Ok(sessions)
}

pub async fn renew_session(
    pool: &PgPool,
    session_id: Uuid,
    new_expiry: DateTime<Utc>,
) -> Result<Session, AuthError> {
    let session = sqlx::query_as!(
        Session,
        r#"
        UPDATE sessions
        SET expires_at = $2
        WHERE id = $1
        RETURNING id, user_id, expires_at, created_at
        "#,
        session_id,
        new_expiry
    )
    .fetch_one(pool) // Will fail if session not found/expired
    .await?;
    Ok(session)
}

pub async fn prune_user_sessions(
    pool: &PgPool,
    user_id: Uuid,
    max_sessions: i64,
) -> Result<(), AuthError> {
    // Keep only the 'max_sessions' most recent sessions
    // Using a subquery to find IDs to KEEP
    // Note: If fewer than max_sessions exist, nothing is deleted.
    sqlx::query!(
        r#"
        DELETE FROM sessions
        WHERE user_id = $1
        AND id NOT IN (
            SELECT id FROM sessions
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2
        )
        "#,
        user_id,
        max_sessions
    )
    .execute(pool)
    .await?;
    Ok(())
}
