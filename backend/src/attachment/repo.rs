use crate::attachment::models::Attachment;
use crate::business::metadata::{AttachmentEntityType, AttachmentId};
use sqlx::PgPool;
use uuid::Uuid;

/// Insert attachment metadata into database
#[allow(clippy::too_many_arguments)]
pub async fn insert_attachment(
    pool: &PgPool,
    id: AttachmentId,
    entity_type: AttachmentEntityType,
    entity_id: Uuid,
    file_key: String,
    file_name: String,
    mime_type: String,
    file_size: i64,
    uploaded_by: Option<Uuid>,
) -> Result<Attachment, sqlx::Error> {
    sqlx::query_as!(
        Attachment,
        r#"INSERT INTO attachments (
            id, entity_type, entity_id, file_key, file_name, mime_type, file_size, uploaded_by
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING 
            id as "id: _",
            entity_type as "entity_type: _",
            entity_id,
            file_key,
            file_name,
            mime_type,
            file_size,
            uploaded_by,
            created_at"#,
        id.0,
        entity_type as AttachmentEntityType,
        entity_id,
        file_key,
        file_name,
        mime_type,
        file_size,
        uploaded_by
    )
    .fetch_one(pool)
    .await
}

/// Get attachment by ID
pub async fn get_attachment(
    pool: &PgPool,
    id: AttachmentId,
) -> Result<Option<Attachment>, sqlx::Error> {
    sqlx::query_as!(
        Attachment,
        r#"SELECT 
            id as "id: _",
            entity_type as "entity_type: _",
            entity_id,
            file_key,
            file_name,
            mime_type,
            file_size,
            uploaded_by,
            created_at
        FROM attachments 
        WHERE id = $1"#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

/// List attachments by entity
pub async fn list_by_entity(
    pool: &PgPool,
    entity_type: AttachmentEntityType,
    entity_id: Uuid,
) -> Result<Vec<Attachment>, sqlx::Error> {
    sqlx::query_as!(
        Attachment,
        r#"SELECT 
            id as "id: _",
            entity_type as "entity_type: _",
            entity_id,
            file_key,
            file_name,
            mime_type,
            file_size,
            uploaded_by,
            created_at
        FROM attachments 
        WHERE entity_type = $1 AND entity_id = $2
        ORDER BY created_at DESC"#,
        entity_type as AttachmentEntityType,
        entity_id
    )
    .fetch_all(pool)
    .await
}

/// Delete attachment from database
pub async fn delete_attachment(pool: &PgPool, id: AttachmentId) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM attachments WHERE id = $1", id.0)
        .execute(pool)
        .await?;

    Ok(())
}

/// Calculate total storage usage for an organization (in bytes)
pub async fn get_org_storage_usage(
    pool: &PgPool,
    org_id: crate::business::metadata::OrganizationId,
) -> Result<i64, sqlx::Error> {
    // Sum file_size of attachments linked to this org's outlets
    // This is a simplified check. Ideally we'd check all entities belonging to the org.
    let usage = sqlx::query!(
        r#"
        SELECT COALESCE(SUM(a.file_size), 0)::bigint as "total!"
        FROM attachments a
        JOIN outlets o ON a.entity_id = o.id
        WHERE a.entity_type = 'outlet' AND o.org_id = $1
        "#,
        org_id.0
    )
    .fetch_one(pool)
    .await?
    .total;

    Ok(usage)
}
