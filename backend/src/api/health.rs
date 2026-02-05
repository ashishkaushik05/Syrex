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

pub async fn ready(pool: web::Data<PgPool>) -> HttpResponse {
    match sqlx::query("SELECT 1").execute(pool.get_ref()).await {
        Ok(_) => HttpResponse::Ok().json(json!({
            "status": "ready"
        })),
        Err(e) => {
            eprintln!("Health check failed: {}", e);
            HttpResponse::ServiceUnavailable().json(json!({
                "status": "not_ready",
                "error": "Database unavailable"
            }))
        }
    }
}
