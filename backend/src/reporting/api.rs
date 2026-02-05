use crate::common::models::{PaginatedResponse, PaginationMeta};
use crate::common::validation::ValidatedQuery;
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
            )
            .service(
                web::resource("/dashboard")
                    .route(web::get().to(dashboard_stats))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            ),
    )
    .service(
        web::scope("/analytics")
            .service(
                web::resource("/complaint-trend")
                    .route(web::get().to(get_complaint_trend))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/sales-trend")
                    .route(web::get().to(get_sales_trend))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/top-products")
                    .route(web::get().to(get_top_products))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            ),
    )
    .service(
        web::scope("/export").service(
            web::resource("/assets")
                .route(web::get().to(export_assets))
                .wrap(PermissionGuard::new(PermissionKey::ReportsExport)),
        ),
    );
}

/// GET /api/v1/reports/inventory/stock?org_id=<uuid>&limit=50&offset=0
/// Returns current stock by outlet and product using pagination
async fn inventory_stock(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<InventoryStockQuery>,
) -> Result<HttpResponse, ReportError> {
    let limit = query.0.limit.unwrap_or(50).max(1).min(100);
    let offset = query.0.offset.unwrap_or(0).max(0);

    let (items, total) = service::get_inventory_stock(&pool, query.0.org_id, limit, offset).await?;

    let response = PaginatedResponse {
        data: items,
        pagination: PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/v1/reports/complaints/summary?org_id=<uuid>
/// Returns complaint counts by status
async fn complaint_summary(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let summary = service::get_complaint_summary(&pool, query.0.org_id).await?;
    Ok(HttpResponse::Ok().json(summary))
}

/// GET /api/v1/reports/complaints?org_id=<uuid>&status=<status>&limit=50&offset=0
/// Returns paginated complaint list with optional filters
async fn complaint_list(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ComplaintListQuery>,
) -> Result<HttpResponse, ReportError> {
    let limit = query.0.limit.unwrap_or(50).max(1).min(100);
    let offset = query.0.offset.unwrap_or(0).max(0);

    let (items, total) =
        service::list_complaints(&pool, query.0.org_id, query.0.status.clone(), limit, offset)
            .await?;

    let response = PaginatedResponse {
        data: items,
        pagination: PaginationMeta {
            limit,
            offset,
            total,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/v1/reports/warranty/summary?org_id=<uuid>
/// Returns warranty metrics including average resolution time
async fn warranty_summary(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let summary = service::get_warranty_summary(&pool, query.0.org_id).await?;
    Ok(HttpResponse::Ok().json(summary))
}

/// GET /api/v1/reports/assets/failure-rate?org_id=<uuid>
/// Returns failure rate per product
async fn asset_failure_rate(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let rates = service::get_asset_failure_rate(&pool, query.0.org_id).await?;
    Ok(HttpResponse::Ok().json(rates))
}

/// GET /api/v1/reports/dashboard?org_id=<uuid>
/// Returns consolidated dashboard statistics
async fn dashboard_stats(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let stats = service::get_dashboard_stats(&pool, query.0.org_id).await?;
    Ok(HttpResponse::Ok().json(stats))
}

async fn get_complaint_trend(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let result = service::get_complaint_trend(&pool, query.0.org_id).await?;
    Ok(HttpResponse::Ok().json(result))
}

async fn get_sales_trend(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let result = service::get_sales_trend(&pool, query.0.org_id).await?;
    Ok(HttpResponse::Ok().json(result))
}

async fn get_top_products(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<AnalyticsQuery>,
) -> Result<HttpResponse, ReportError> {
    let limit = query.0.limit.unwrap_or(5);
    let result = service::get_top_products(&pool, query.0.org_id, limit).await?;
    Ok(HttpResponse::Ok().json(result))
}

async fn export_assets(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let rows = service::export_assets(&pool, query.0.org_id).await?;

    let mut csv = String::from(
        "id,serial_number,product_name,status,outlet_name,condition,manufactured_at,created_at\n",
    );
    for row in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            row.id,
            row.serial_number,
            row.product_name,
            row.status,
            row.outlet_name.unwrap_or_default().replace(',', " "), // Basic escaping
            row.condition,
            row.manufactured_at,
            row.created_at
        ));
    }

    Ok(HttpResponse::Ok()
        .content_type("text/csv")
        .insert_header((
            "Content-Disposition",
            "attachment; filename=\"assets_export.csv\"",
        ))
        .body(csv))
}
