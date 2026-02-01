use crate::reporting::{errors::ReportError, models::*, service};
use actix_web::{HttpResponse, get, web};
use sqlx::PgPool;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/reports")
            .service(inventory_stock)
            .service(complaint_summary)
            .service(complaint_list)
            .service(warranty_summary)
            .service(asset_failure_rate),
    );
}

/// GET /api/v1/reports/inventory/stock
/// Returns current stock by outlet and product
#[get("/inventory/stock")]
async fn inventory_stock(pool: web::Data<PgPool>) -> Result<HttpResponse, ReportError> {
    // TODO: Add IAM check for report.view permission
    let stock = service::get_inventory_stock(&pool).await?;
    Ok(HttpResponse::Ok().json(stock))
}

/// GET /api/v1/reports/complaints/summary
/// Returns complaint counts by status
#[get("/complaints/summary")]
async fn complaint_summary(pool: web::Data<PgPool>) -> Result<HttpResponse, ReportError> {
    // TODO: Add IAM check for report.view permission
    let summary = service::get_complaint_summary(&pool).await?;
    Ok(HttpResponse::Ok().json(summary))
}

/// GET /api/v1/reports/complaints
/// Returns paginated complaint list with optional filters
#[get("/complaints")]
async fn complaint_list(
    pool: web::Data<PgPool>,
    filters: web::Query<ComplaintFilters>,
) -> Result<HttpResponse, ReportError> {
    // TODO: Add IAM check for report.view permission
    let complaints = service::list_complaints(&pool, filters.into_inner()).await?;
    Ok(HttpResponse::Ok().json(complaints))
}

/// GET /api/v1/reports/warranty/summary
/// Returns warranty metrics including average resolution time
#[get("/warranty/summary")]
async fn warranty_summary(pool: web::Data<PgPool>) -> Result<HttpResponse, ReportError> {
    // TODO: Add IAM check for report.view permission
    let summary = service::get_warranty_summary(&pool).await?;
    Ok(HttpResponse::Ok().json(summary))
}

/// GET /api/v1/reports/assets/failure-rate
/// Returns failure rate per product
#[get("/assets/failure-rate")]
async fn asset_failure_rate(pool: web::Data<PgPool>) -> Result<HttpResponse, ReportError> {
    // TODO: Add IAM check for report.view permission
    let rates = service::get_asset_failure_rate(&pool).await?;
    Ok(HttpResponse::Ok().json(rates))
}
