use super::models::{
    BatchTransferRequest, CreateAssetRequest, ListAssetsQuery, SellAssetRequest,
    TransferAssetRequest, UpdateAssetRequest,
};
use super::service;
use crate::auth::errors::AuthError;
use crate::business::metadata::{AssetCondition, AssetId, AssetStatus, ProductId};
use crate::common::validation::{ValidatedJson, ValidatedQuery};
use crate::storage::StorageService;
use actix_multipart::Multipart;
use actix_web::{HttpResponse, Responder, guard, web};
use futures_util::StreamExt;
use sqlx::PgPool;
use validator::Validate; // Added import

pub async fn create_asset_json(
    pool: web::Data<PgPool>,
    storage: web::Data<StorageService>,
    req: ValidatedJson<CreateAssetRequest>,
) -> Result<impl Responder, AuthError> {
    let asset = service::create_asset(&pool, &storage, req.into_inner(), None)
        .await
        .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    Ok(HttpResponse::Created().json(asset))
}

pub async fn create_asset(
    pool: web::Data<PgPool>,
    storage: web::Data<StorageService>,
    mut payload: Multipart,
) -> Result<impl Responder, AuthError> {
    let mut product_id: Option<ProductId> = None;
    let mut serial_number: Option<String> = None;
    let mut current_outlet_id: Option<crate::business::metadata::OutletId> = None;
    let mut image_data: Option<(Vec<u8>, String)> = None;

    // Parse multipart form data
    while let Some(item) = payload.next().await {
        let mut field =
            item.map_err(|e| AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into())))?;
        let content_disposition = field.content_disposition();
        let field_name = content_disposition.get_name().unwrap_or("");

        match field_name {
            "product_id" => {
                let mut bytes = Vec::new();
                while let Some(chunk) = field.next().await {
                    let data = chunk.map_err(|e| {
                        AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                    })?;
                    bytes.extend_from_slice(&data);
                }
                let id_str = String::from_utf8(bytes).map_err(|e| {
                    AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                })?;
                product_id = Some(ProductId(uuid::Uuid::parse_str(&id_str).map_err(|e| {
                    AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                })?));
            }
            "serial_number" => {
                let mut bytes = Vec::new();
                while let Some(chunk) = field.next().await {
                    let data = chunk.map_err(|e| {
                        AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                    })?;
                    bytes.extend_from_slice(&data);
                }
                serial_number = Some(String::from_utf8(bytes).map_err(|e| {
                    AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                })?);
            }
            "current_outlet_id" => {
                let mut bytes = Vec::new();
                while let Some(chunk) = field.next().await {
                    let data = chunk.map_err(|e| {
                        AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                    })?;
                    bytes.extend_from_slice(&data);
                }
                let id_str = String::from_utf8(bytes).map_err(|e| {
                    AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                })?;
                current_outlet_id = Some(crate::business::metadata::OutletId(
                    uuid::Uuid::parse_str(&id_str).map_err(|e| {
                        AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                    })?,
                ));
            }
            "image" => {
                let filename = content_disposition
                    .get_filename()
                    .unwrap_or("image.jpg")
                    .to_string();
                let mut bytes = Vec::new();
                while let Some(chunk) = field.next().await {
                    let data = chunk.map_err(|e| {
                        AuthError::DatabaseError(sqlx::Error::Decode(e.to_string().into()))
                    })?;
                    bytes.extend_from_slice(&data);
                }
                image_data = Some((bytes, filename));
            }
            _ => {}
        }
    }

    let product_id = product_id.ok_or_else(|| {
        AuthError::DatabaseError(sqlx::Error::Decode("Missing product_id".into()))
    })?;
    let serial_number = serial_number.ok_or_else(|| {
        AuthError::DatabaseError(sqlx::Error::Decode("Missing serial_number".into()))
    })?;

    let req = CreateAssetRequest {
        product_id,
        serial_number,
        current_outlet_id,
        manufactured_at: None,
    };

    // Manually validate request since it's multipart
    if let Err(e) = req.validate() {
        return Err(AuthError::InvalidInput(e.to_string()));
    }

    let asset = service::create_asset(&pool, &storage, req, image_data)
        .await
        .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    Ok(HttpResponse::Created().json(asset))
}

pub async fn get_asset(
    pool: web::Data<PgPool>,
    serial: web::Path<String>,
) -> Result<impl Responder, AuthError> {
    let asset = service::get_asset(&pool, &serial.into_inner())
        .await
        .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    match asset {
        Some(a) => Ok(HttpResponse::Ok().json(a)),
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

pub async fn transfer_asset(
    pool: web::Data<PgPool>,
    id: web::Path<AssetId>,
    req: ValidatedJson<TransferAssetRequest>,
) -> Result<impl Responder, AuthError> {
    let asset = service::transfer_asset(&pool, id.into_inner(), req.into_inner())
        .await
        .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(asset))
}

pub async fn mark_sold(
    pool: web::Data<PgPool>,
    id: web::Path<AssetId>,
    req: ValidatedJson<SellAssetRequest>,
) -> Result<impl Responder, AuthError> {
    let asset = service::mark_sold(&pool, id.into_inner(), req.into_inner())
        .await
        .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(asset))
}

pub async fn list_assets(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ListAssetsQuery>,
) -> Result<impl Responder, AuthError> {
    let query = query.into_inner();
    tracing::debug!(
        "Listing assets with filters: status={:?}, limit={}, offset={}",
        query.status,
        query.limit.unwrap_or(50),
        query.offset.unwrap_or(0)
    );
    let status = match query.status {
        Some(s) => Some(
            serde_json::from_value::<AssetStatus>(serde_json::Value::String(s))
                .map_err(|_| AuthError::InvalidInput("Invalid status".to_string()))?,
        ),
        None => None,
    };

    let (assets, total) = service::list_assets(
        &pool,
        query.outlet_id,
        query.product_id,
        status,
        query.search.clone(),
        query.limit,
        query.offset,
    )
    .await
    .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = query.offset.unwrap_or(0).max(0);

    let response = crate::common::models::PaginatedResponse {
        data: assets,
        pagination: crate::common::models::PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

pub async fn update_asset(
    pool: web::Data<PgPool>,
    id: web::Path<AssetId>,
    req: ValidatedJson<UpdateAssetRequest>,
) -> Result<impl Responder, AuthError> {
    let req = req.into_inner();

    let status = match req.status {
        Some(s) => Some(
            serde_json::from_value::<AssetStatus>(serde_json::Value::String(s))
                .map_err(|_| AuthError::InvalidInput("Invalid status".to_string()))?,
        ),
        None => None,
    };

    let condition = match req.condition {
        Some(s) => Some(
            serde_json::from_value::<AssetCondition>(serde_json::Value::String(s))
                .map_err(|_| AuthError::InvalidInput("Invalid condition".to_string()))?,
        ),
        None => None,
    };

    let asset = service::update_asset(
        &pool,
        id.into_inner(),
        status,
        condition,
        req.current_outlet_id,
    )
    .await
    .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(asset))
}

pub async fn batch_transfer(
    pool: web::Data<PgPool>,
    req: ValidatedJson<BatchTransferRequest>,
) -> Result<impl Responder, AuthError> {
    let count = service::batch_transfer(&pool, req.into_inner())
        .await
        .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(serde_json::json!({ "count": count })))
}

pub async fn batch_create_assets(
    pool: web::Data<PgPool>,
    req: ValidatedJson<super::models::BatchCreateAssetsRequest>,
) -> Result<impl Responder, AuthError> {
    let assets = service::batch_create_assets(&pool, req.into_inner())
        .await
        .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    Ok(HttpResponse::Created().json(assets))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/inventory").service(
            web::scope("/assets")
                .service(
                    web::resource("")
                        .route(
                            web::get()
                                .to(list_assets)
                                .wrap(PermissionGuard::new(PermissionKey::AssetsRead)),
                        )
                        .route(
                            web::post()
                                .guard(guard::Header("content-type", "application/json"))
                                .to(create_asset_json)
                                .wrap(PermissionGuard::new(PermissionKey::AssetsWrite)),
                        )
                        .route(
                            web::post()
                                .to(create_asset)
                                .wrap(PermissionGuard::new(PermissionKey::AssetsWrite)),
                        ),
                )
                .service(
                    web::resource("/batch")
                        .route(web::post().to(batch_create_assets))
                        .wrap(PermissionGuard::new(PermissionKey::AssetsWrite)),
                )
                .service(
                    web::resource("/batch/transfer")
                        .route(web::post().to(batch_transfer))
                        .wrap(PermissionGuard::new(PermissionKey::AssetsWrite)),
                )
                .service(
                    web::resource("/batch/delete")
                        .route(web::post().to(batch_delete))
                        .wrap(PermissionGuard::new(PermissionKey::AssetsDelete)),
                )
                // Item operations: Get (GET) and Update (PATCH)
                .service(
                    web::resource("/{id}")
                        .route(
                            web::get()
                                .to(get_asset)
                                .wrap(PermissionGuard::new(PermissionKey::AssetsRead)),
                        )
                        .route(
                            web::patch()
                                .to(update_asset)
                                .wrap(PermissionGuard::new(PermissionKey::AssetsWrite)),
                        ),
                )
                .service(
                    web::resource("/{id}/transfer")
                        .route(web::post().to(transfer_asset))
                        .wrap(PermissionGuard::new(PermissionKey::AssetsWrite)),
                )
                .service(
                    web::resource("/{id}/sold")
                        .route(web::post().to(mark_sold))
                        .wrap(PermissionGuard::new(PermissionKey::AssetsWrite)),
                ),
        ),
    );
}

pub async fn batch_delete(
    pool: web::Data<PgPool>,
    req: ValidatedJson<super::models::BatchDeleteRequest>,
) -> Result<impl Responder, AuthError> {
    let count = service::batch_delete(&pool, req.into_inner())
        .await
        .map_err(|e: crate::inventory::errors::InventoryError| -> AuthError { e.into() })?;

    Ok(HttpResponse::Ok().json(serde_json::json!({ "count": count })))
}
