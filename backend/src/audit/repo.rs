use super::models::AuditLog;
use crate::business::metadata::{AuditEntityType, OrganizationId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn insert_audit(pool: &PgPool, log: AuditLog) -> Result<AuditLog, sqlx::Error> {
    sqlx::query_as!(
        AuditLog,
        r#"
        INSERT INTO audit_logs (
            id, user_id, org_id, entity_type, entity_id, action, old_data, new_data
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING
            id as "id: _",
            user_id as "user_id: _",
            org_id as "org_id: _",
            entity_type as "entity_type: AuditEntityType",
            entity_id,
            action,
            old_data,
            new_data,
            created_at as "created_at!"
        "#,
        log.id.0,
        log.user_id.map(|id| id.0),
        log.org_id.map(|id| id.0),
        log.entity_type as AuditEntityType, // or just log.entity_type if type matches, SQLx handles Postgres enum or text mapping if configured. But here it's TEXT column in DB?
        // Wait, migration says `entity_type TEXT NOT NULL`.
        // metadata.rs says `impl_sqlx_enum_as_text!(AuditEntityType)`.
        // So we should pass generic type or string.
        // `impl_sqlx_enum_as_text` usually implements Type<Postgres> for the enum to be compatible with TEXT or custom enum.
        // `query_as!` validates against DB. DB has text. Enum implements Type<Postgres> as TEXT (via generic string? No, usually generic).
        // Let's rely on standard sqlx mapping. If it fails, I'll convert to string.
        log.entity_id,
        log.action,
        log.old_data,
        log.new_data
    )
    .fetch_one(pool)
    .await
}

pub async fn list_by_entity(
    pool: &PgPool,
    entity_type: AuditEntityType,
    entity_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AuditLog>, i64), sqlx::Error> {
    let count = sqlx::query!(
        r#"
        SELECT count(*) as "count!"
        FROM audit_logs
        WHERE entity_type = $1 AND entity_id = $2
        "#,
        entity_type as AuditEntityType,
        entity_id
    )
    .fetch_one(pool)
    .await?
    .count;

    let logs = sqlx::query_as!(
        AuditLog,
        r#"
        SELECT
            id as "id: _",
            user_id as "user_id: _",
            org_id as "org_id: _",
            entity_type as "entity_type: AuditEntityType",
            entity_id,
            action,
            old_data,
            new_data,
            created_at as "created_at!"
        FROM audit_logs
        WHERE entity_type = $1 AND entity_id = $2
        ORDER BY created_at DESC
        LIMIT $3 OFFSET $4
        "#,
        entity_type as AuditEntityType,
        entity_id,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((logs, count))
}

pub async fn list_by_org(
    pool: &PgPool,
    org_id: OrganizationId,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AuditLog>, i64), sqlx::Error> {
    let count = sqlx::query!(
        r#"
        SELECT count(*) as "count!"
        FROM audit_logs
        WHERE org_id = $1
        "#,
        org_id.0
    )
    .fetch_one(pool)
    .await?
    .count;

    let logs = sqlx::query_as!(
        AuditLog,
        r#"
        SELECT
            id as "id: _",
            user_id as "user_id: _",
            org_id as "org_id: _",
            entity_type as "entity_type: AuditEntityType",
            entity_id,
            action,
            old_data,
            new_data,
            created_at as "created_at!"
        FROM audit_logs
        WHERE org_id = $1
        ORDER BY created_at DESC
        LIMIT $2 OFFSET $3
        "#,
        org_id.0,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((logs, count))
}

pub async fn list_by_user(
    pool: &PgPool,
    user_id: UserId,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AuditLog>, i64), sqlx::Error> {
    let count = sqlx::query!(
        r#"
        SELECT count(*) as "count!"
        FROM audit_logs
        WHERE user_id = $1
        "#,
        user_id.0
    )
    .fetch_one(pool)
    .await?
    .count;

    let logs = sqlx::query_as!(
        AuditLog,
        r#"
        SELECT
            id as "id: _",
            user_id as "user_id: _",
            org_id as "org_id: _",
            entity_type as "entity_type: AuditEntityType",
            entity_id,
            action,
            old_data,
            new_data,
            created_at as "created_at!"
        FROM audit_logs
        WHERE user_id = $1
        ORDER BY created_at DESC
        LIMIT $2 OFFSET $3
        "#,
        user_id.0,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((logs, count))
}
