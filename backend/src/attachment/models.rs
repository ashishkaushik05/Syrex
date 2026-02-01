use crate::business::metadata::{AttachmentEntityType, AttachmentId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: AttachmentId,
    pub entity_type: AttachmentEntityType,
    pub entity_id: Uuid,
    pub file_key: String,
    pub file_name: String,
    pub mime_type: String,
    pub file_size: i64,
    pub uploaded_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct PresignUploadRequest {
    pub file_name: String,
    pub mime_type: String,
    pub file_size: i64,
}

#[derive(Debug, Serialize)]
pub struct PresignUploadResponse {
    pub upload_url: String,
    pub file_key: String,
}

#[derive(Debug, Deserialize)]
pub struct FinalizeAttachmentRequest {
    pub entity_type: AttachmentEntityType,
    pub entity_id: Uuid,
    pub file_key: String,
    pub file_name: String,
    pub mime_type: String,
    pub file_size: i64,
}

#[derive(Debug, Serialize)]
pub struct DownloadUrlResponse {
    pub download_url: String,
}
