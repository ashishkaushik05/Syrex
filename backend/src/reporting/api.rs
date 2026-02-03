use crate::reporting::{errors::ReportError, models::*, service};
use actix_web::{HttpResponse, web};
use sqlx::PgPool;

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/reports")
            // All report operations require ReportView
            .service(
                web::resource("/inventory/stock")
                    .route(web::get().to(inventory_stock))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/complaints/summary")
                    .route(web::get().to(complaint_summary))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/complaints")
                    .route(web::get().to(complaint_list))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/warranty/summary")
                    .route(web::get().to(warranty_summary))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/assets/failure-rate")
                    .route(web::get().to(asset_failure_rate))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            ),
    );
}

/// GET /api/v1/reports/inventory/stock?org_id=<uuid>
/// Returns current stock by outlet and product
async fn inventory_stock(pool: web::Data<PgPool>) -> Result<HttpResponse, ReportError> {
    let stock = service::get_inventory_stock(&pool).await?;
    Ok(HttpResponse::Ok().json(stock))
}

/// GET /api/v1/reports/complaints/summary?org_id=<uuid>
/// Returns complaint counts by status
async fn complaint_summary(pool: web::Data<PgPool>) -> Result<HttpResponse, ReportError> {
    let summary = service::get_complaint_summary(&pool).await?;
    Ok(HttpResponse::Ok().json(summary))
}

/// GET /api/v1/reports/complaints?org_id=<uuid>
/// Returns paginated complaint list with optional filters
async fn complaint_list(
    pool: web::Data<PgPool>,
    query: web::Query<ComplaintFiltersWithOrg>,
) -> Result<HttpResponse, ReportError> {
    let filters = ComplaintFilters {
        status: query.status.clone(),
        pagination: PaginationParams {
            limit: query.page_size.unwrap_or(50),
            offset: query.page.unwrap_or(0) * query.page_size.unwrap_or(50),
        },
    };
    let complaints = service::list_complaints(&pool, filters).await?;
    Ok(HttpResponse::Ok().json(complaints))
}

/// GET /api/v1/reports/warranty/summary?org_id=<uuid>
/// Returns warranty metrics including average resolution time
async fn warranty_summary(pool: web::Data<PgPool>) -> Result<HttpResponse, ReportError> {
    let summary = service::get_warranty_summary(&pool).await?;
    Ok(HttpResponse::Ok().json(summary))
}

/// GET /api/v1/reports/assets/failure-rate?org_id=<uuid>
/// Returns failure rate per product
async fn asset_failure_rate(pool: web::Data<PgPool>) -> Result<HttpResponse, ReportError> {
    let rates = service::get_asset_failure_rate(&pool).await?;
    Ok(HttpResponse::Ok().json(rates))
}
