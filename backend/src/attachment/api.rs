use crate::attachment::{
    errors::AttachmentError,
    models::{FinalizeAttachmentRequest, PresignUploadRequest},
    service,
};
use crate::auth::models::Identity;
use crate::business::metadata::{AttachmentEntityType, AttachmentId};
use crate::storage::MinioClient;
use actix_web::{HttpMessage, HttpRequest, HttpResponse, delete, get, post, web};
use sqlx::PgPool;
use uuid::Uuid;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/attachments")
            .service(presign_upload)
            .service(finalize_attachment)
            .service(get_download_url)
            .service(list_by_entity)
            .service(delete_attachment),
    );
}

/// POST /api/v1/attachments/presign
/// Generate presigned upload URL
#[post("/presign")]
async fn presign_upload(
    minio: web::Data<MinioClient>,
    req: web::Json<PresignUploadRequest>,
) -> Result<HttpResponse, AttachmentError> {
    let response = service::create_upload_session(&minio, req.into_inner()).await?;
    Ok(HttpResponse::Ok().json(response))
}

/// POST /api/v1/attachments
/// Finalize attachment after upload
#[post("")]
async fn finalize_attachment(
    pool: web::Data<PgPool>,
    req: web::Json<FinalizeAttachmentRequest>,
    http_req: HttpRequest,
) -> Result<HttpResponse, AttachmentError> {
    let identity = http_req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or(AttachmentError::Unauthorized)?;

    let user_id = Some(identity.user_id);
    let attachment = service::finalize_attachment(&pool, req.into_inner(), user_id).await?;
    Ok(HttpResponse::Created().json(attachment))
}

/// GET /api/v1/attachments/{id}/download
/// Get presigned download URL
#[get("/{id}/download")]
async fn get_download_url(
    pool: web::Data<PgPool>,
    minio: web::Data<MinioClient>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AttachmentError> {
    let attachment_id = AttachmentId(*id);
    let response = service::get_download_url(&pool, &minio, attachment_id).await?;
    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/v1/attachments/entity/{type}/{id}
/// List attachments by entity
#[get("/entity/{entity_type}/{entity_id}")]
async fn list_by_entity(
    pool: web::Data<PgPool>,
    path: web::Path<(String, Uuid)>,
) -> Result<HttpResponse, AttachmentError> {
    let (entity_type_str, entity_id) = path.into_inner();

    // Parse entity type
    let entity_type: AttachmentEntityType =
        serde_json::from_value(serde_json::Value::String(entity_type_str))
            .map_err(|_| AttachmentError::NotFound("Invalid entity type".to_string()))?;

    let attachments = service::list_by_entity(&pool, entity_type, entity_id).await?;
    Ok(HttpResponse::Ok().json(attachments))
}

/// DELETE /api/v1/attachments/{id}
/// Delete attachment
#[delete("/{id}")]
async fn delete_attachment(
    pool: web::Data<PgPool>,
    minio: web::Data<MinioClient>,
    id: web::Path<Uuid>,
    req: HttpRequest,
) -> Result<HttpResponse, AttachmentError> {
    let identity = req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or(AttachmentError::Unauthorized)?;

    let attachment_id = AttachmentId(*id);
    let user_id = identity.user_id;
    service::delete_attachment(&pool, &minio, attachment_id, user_id).await?;
    Ok(HttpResponse::NoContent().finish())
}
