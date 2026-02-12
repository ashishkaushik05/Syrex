use crate::attachment::{
    errors::AttachmentError,
    models::{FinalizeAttachmentRequest, PresignUploadRequest},
    service,
};
use crate::auth::models::Identity;
use crate::business::metadata::{AttachmentEntityType, AttachmentId};
use crate::common::validation::ValidatedJson;
use crate::storage::MinioClient;
use actix_web::{HttpMessage, HttpRequest, HttpResponse, web};
use sqlx::PgPool;
use uuid::Uuid;

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/attachments")
            // Read operations - require AttachmentRead
            .service(
                web::resource("/{id}/download")
                    .route(web::get().to(get_download_url))
                    .wrap(PermissionGuard::new(PermissionKey::AttachmentRead)),
            )
            .service(
                web::resource("/entity/{entity_type}/{entity_id}")
                    .route(web::get().to(list_by_entity))
                    .wrap(PermissionGuard::new(PermissionKey::AttachmentRead)),
            )
            // Write operations - require AttachmentWrite
            .service(
                web::resource("/presign")
                    .route(web::post().to(presign_upload))
                    .wrap(PermissionGuard::new(PermissionKey::AttachmentWrite)),
            )
            .service(
                web::resource("")
                    .route(web::post().to(finalize_attachment))
                    .wrap(PermissionGuard::new(PermissionKey::AttachmentWrite)),
            )
            // Delete operations - require AttachmentDelete
            .service(
                web::resource("/{id}")
                    .route(web::delete().to(delete_attachment))
                    .wrap(PermissionGuard::new(PermissionKey::AttachmentDelete)),
            ),
    );
}

/// POST /api/v1/attachments/presign
/// Generate presigned upload URL
async fn presign_upload(
    pool: web::Data<PgPool>,
    minio: web::Data<MinioClient>,
    req: ValidatedJson<PresignUploadRequest>,
    http_req: HttpRequest,
) -> Result<HttpResponse, AttachmentError> {
    use crate::business::metadata::OrganizationId;
    let org_id = http_req.extensions().get::<OrganizationId>().cloned();

    let response = service::create_upload_session(&pool, &minio, req.into_inner(), org_id).await?;
    Ok(HttpResponse::Ok().json(response))
}

/// POST /api/v1/attachments
/// Finalize attachment after upload
async fn finalize_attachment(
    pool: web::Data<PgPool>,
    req: ValidatedJson<FinalizeAttachmentRequest>,
    http_req: HttpRequest,
) -> Result<HttpResponse, AttachmentError> {
    let identity = http_req
        .extensions()
        .get::<std::sync::Arc<Identity>>()
        .cloned()
        .ok_or(AttachmentError::Unauthorized)?;

    let user_id = Some(identity.user_id);
    let attachment = service::finalize_attachment(&pool, req.into_inner(), user_id).await?;
    Ok(HttpResponse::Created().json(attachment))
}

/// GET /api/v1/attachments/{id}/download
/// Get presigned download URL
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
async fn delete_attachment(
    pool: web::Data<PgPool>,
    minio: web::Data<MinioClient>,
    id: web::Path<Uuid>,
    req: HttpRequest,
) -> Result<HttpResponse, AttachmentError> {
    let identity = req
        .extensions()
        .get::<std::sync::Arc<Identity>>()
        .cloned()
        .ok_or(AttachmentError::Unauthorized)?;

    let attachment_id = AttachmentId(*id);
    let user_id = identity.user_id;
    service::delete_attachment(&pool, &minio, attachment_id, user_id).await?;
    Ok(HttpResponse::NoContent().finish())
}
