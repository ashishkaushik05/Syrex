use crate::business::metadata::{AttachmentEntityType, AttachmentId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::{Validate, ValidationError};

fn validate_mime_type(mime: &str) -> Result<(), ValidationError> {
    let whitelist = [
        "image/jpeg",
        "image/png",
        "image/webp",
        "application/pdf",
        "text/plain",
        "text/csv",
    ];
    if !whitelist.contains(&mime) {
        return Err(ValidationError::new("invalid_mime_type"));
    }
    Ok(())
}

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

#[derive(Debug, Deserialize, Validate)]
pub struct PresignUploadRequest {
    #[validate(length(min = 1, max = 255))]
    pub file_name: String,
    #[validate(length(min = 1, max = 100), custom(function = "validate_mime_type"))]
    pub mime_type: String,
    #[validate(range(min = 1, max = 10485760))] // 10MB limit
    pub file_size: i64,
}

#[derive(Debug, Serialize)]
pub struct PresignUploadResponse {
    pub upload_url: String,
    pub file_key: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct FinalizeAttachmentRequest {
    pub entity_type: AttachmentEntityType,
    pub entity_id: Uuid,
    #[validate(length(min = 1))]
    pub file_key: String,
    #[validate(length(min = 1, max = 255))]
    pub file_name: String,
    #[validate(length(min = 1, max = 100), custom(function = "validate_mime_type"))]
    pub mime_type: String,
    #[validate(range(min = 1))]
    pub file_size: i64,
}

#[derive(Debug, Serialize)]
pub struct DownloadUrlResponse {
    pub download_url: String,
}
