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
        web::scope("/export")
            .service(
                web::resource("/assets")
                    .route(web::get().to(export_assets))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsExport)),
            )
            .service(
                web::resource("/complaints")
                    .route(web::get().to(export_complaints))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsExport)),
            )
            .service(
                web::resource("/warranties")
                    .route(web::get().to(export_warranties))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsExport)),
            )
            .service(
                web::resource("/audit")
                    .route(web::get().to(export_audit))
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
    let limit = query.0.limit.unwrap_or(50).clamp(1, 100);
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
    let limit = query.0.limit.unwrap_or(50).clamp(1, 100);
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

async fn export_complaints(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let rows = service::export_complaints(&pool, query.0.org_id).await?;

    let mut csv =
        String::from("id,title,status,customer_phone,asset_serial_number,outlet_name,created_at\n");
    for row in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            row.id,
            row.description.replace(',', " "), // Basic escaping
            row.status,
            row.customer_phone,
            row.asset_serial_number.unwrap_or_default(),
            row.outlet_name.unwrap_or_default().replace(',', " "),
            row.created_at
        ));
    }

    Ok(HttpResponse::Ok()
        .content_type("text/csv")
        .insert_header((
            "Content-Disposition",
            "attachment; filename=\"complaints_export.csv\"",
        ))
        .body(csv))
}

async fn export_warranties(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let rows = service::export_warranties(&pool, query.0.org_id).await?;

    let mut csv = String::from(
        "id,warranty_ref_no,status,customer_phone,asset_serial_number,outlet_name,created_at\n",
    );
    for row in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            row.id,
            row.warranty_ref_no.unwrap_or_default(),
            row.status,
            row.customer_phone.unwrap_or_default(),
            row.asset_serial_number,
            row.outlet_name.unwrap_or_default().replace(',', " "),
            row.created_at
        ));
    }

    Ok(HttpResponse::Ok()
        .content_type("text/csv")
        .insert_header((
            "Content-Disposition",
            "attachment; filename=\"warranties_export.csv\"",
        ))
        .body(csv))
}

async fn export_audit(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<ReportQuery>,
) -> Result<HttpResponse, ReportError> {
    let rows = service::export_audit(&pool, query.0.org_id).await?;

    let mut csv = String::from("id,action,entity_type,entity_id,actor_id,created_at\n");
    for row in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{}\n",
            row.id,
            row.action.replace(',', " "),
            row.entity_type,
            row.entity_id,
            row.actor_id,
            row.created_at
        ));
    }

    Ok(HttpResponse::Ok()
        .content_type("text/csv")
        .insert_header((
            "Content-Disposition",
            "attachment; filename=\"audit_export.csv\"",
        ))
        .body(csv))
}
