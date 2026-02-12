use actix_web::{HttpResponse, web};
use serde_json::json;
use sqlx::PgPool;

pub async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "status": "ok"
    }))
}

pub async fn live() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "status": "alive"
    }))
}

use crate::storage::MinioClient;

pub async fn ready(pool: web::Data<PgPool>, minio: web::Data<MinioClient>) -> HttpResponse {
    // Check Database
    if let Err(e) = sqlx::query("SELECT 1").execute(pool.get_ref()).await {
        eprintln!("Health check failed (DB): {}", e);
        return HttpResponse::ServiceUnavailable().json(json!({
            "status": "not_ready",
            "error": "Database unavailable"
        }));
    }

    // Check MinIO
    if let Err(e) = minio.health_check().await {
        eprintln!("Health check failed (MinIO): {}", e);
        return HttpResponse::ServiceUnavailable().json(json!({
            "status": "not_ready",
            "error": "Storage unavailable"
        }));
    }

    HttpResponse::Ok().json(json!({
        "status": "ready"
    }))
}
