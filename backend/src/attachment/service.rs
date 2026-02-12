use crate::attachment::{
    errors::AttachmentError,
    models::{
        Attachment, DownloadUrlResponse, FinalizeAttachmentRequest, PresignUploadRequest,
        PresignUploadResponse,
    },
    repo,
};
use crate::audit;
use crate::business::metadata::{
    AttachmentEntityType, AttachmentId, AuditEntityType, OrganizationId,
};
use crate::storage::MinioClient;
use sqlx::PgPool;
use uuid::Uuid;

/// Virus scanning hook (Stub for future implementation)
pub trait VirusScanner {
    fn scan(&self, file_key: &str) -> Result<bool, AttachmentError>;
}

/// Check if org has exceeded storage quota (Stub)
async fn check_storage_quota(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<(), AttachmentError> {
    if let Some(org) = org_id {
        // Example quota: 10GB
        const MAX_STORAGE_BYTES: i64 = 10 * 1024 * 1024 * 1024;
        let usage = repo::get_org_storage_usage(pool, org).await?;

        if usage >= MAX_STORAGE_BYTES {
            return Err(AttachmentError::Storage(
                "Storage quota exceeded".to_string(),
            ));
        }
    }
    Ok(())
}

/// Create upload session - generates presigned URL and file key
pub async fn create_upload_session(
    pool: &PgPool,
    minio: &MinioClient,
    req: PresignUploadRequest,
    org_id: Option<OrganizationId>,
) -> Result<PresignUploadResponse, AttachmentError> {
    // 1. Check Quota
    check_storage_quota(pool, org_id).await?;

    // 2. Generate unique file key
    let file_id = Uuid::new_v4();
    let extension = req.file_name.rsplit('.').next().unwrap_or("bin");
    let file_key = format!("attachments/{}.{}", file_id, extension);

    // 3. Generate presigned upload URL
    let upload_url = minio
        .generate_presigned_upload(&file_key, &req.mime_type, req.file_size)
        .await
        .map_err(|e| AttachmentError::Storage(e.to_string()))?;

    Ok(PresignUploadResponse {
        upload_url,
        file_key,
    })
}

/// Finalize attachment after upload - save metadata to DB
pub async fn finalize_attachment(
    pool: &PgPool,
    req: FinalizeAttachmentRequest,
    uploaded_by: Option<Uuid>,
) -> Result<Attachment, AttachmentError> {
    let attachment_id = AttachmentId(Uuid::new_v4());

    // Clone fields for audit before moving req
    let entity_type_for_audit = req.entity_type;
    let entity_id_for_audit = req.entity_id;
    let file_name_for_audit = req.file_name.clone();
    let file_size_for_audit = req.file_size;

    // Insert attachment metadata
    let attachment = repo::insert_attachment(
        pool,
        attachment_id,
        req.entity_type,
        req.entity_id,
        req.file_key,
        req.file_name,
        req.mime_type,
        req.file_size,
        uploaded_by,
    )
    .await?;

    // Audit log
    if let Some(user_id) = uploaded_by {
        let metadata = serde_json::json!({
            "entity_type": entity_type_for_audit,
            "entity_id": entity_id_for_audit,
            "file_name": file_name_for_audit,
            "file_size": file_size_for_audit,
        });
        let _ = audit::service::record(
            pool,
            Some(crate::business::metadata::UserId(user_id)),
            None, // org_id
            AuditEntityType::Attachment,
            attachment_id.0,
            "uploaded",
            None::<&serde_json::Value>,
            Some(&metadata),
        )
        .await;
    }

    Ok(attachment)
}

/// Get download URL for attachment
pub async fn get_download_url(
    pool: &PgPool,
    minio: &MinioClient,
    id: AttachmentId,
) -> Result<DownloadUrlResponse, AttachmentError> {
    // Get attachment metadata
    let attachment = repo::get_attachment(pool, id)
        .await?
        .ok_or_else(|| AttachmentError::NotFound(id.0.to_string()))?;

    // Generate presigned download URL
    let download_url = minio
        .generate_presigned_download(&attachment.file_key)
        .await
        .map_err(|e| AttachmentError::Storage(e.to_string()))?;

    Ok(DownloadUrlResponse { download_url })
}

/// List attachments by entity
pub async fn list_by_entity(
    pool: &PgPool,
    entity_type: AttachmentEntityType,
    entity_id: Uuid,
) -> Result<Vec<Attachment>, AttachmentError> {
    let attachments = repo::list_by_entity(pool, entity_type, entity_id).await?;
    Ok(attachments)
}

/// Delete attachment (from MinIO and DB)
pub async fn delete_attachment(
    pool: &PgPool,
    minio: &MinioClient,
    id: AttachmentId,
    user_id: Uuid,
) -> Result<(), AttachmentError> {
    // Get attachment metadata
    let attachment = repo::get_attachment(pool, id)
        .await?
        .ok_or_else(|| AttachmentError::NotFound(id.0.to_string()))?;

    // Delete from MinIO
    minio
        .delete_object(&attachment.file_key)
        .await
        .map_err(|e| AttachmentError::Storage(e.to_string()))?;

    // Delete from DB
    repo::delete_attachment(pool, id).await?;

    // Audit log
    let metadata = serde_json::json!({
        "file_key": attachment.file_key,
        "file_name": attachment.file_name,
    });
    let _ = audit::service::record(
        pool,
        Some(crate::business::metadata::UserId(user_id)),
        None, // org_id
        AuditEntityType::Attachment,
        id.0,
        "deleted",
        Some(&metadata),
        None::<&serde_json::Value>,
    )
    .await;

    Ok(())
}
