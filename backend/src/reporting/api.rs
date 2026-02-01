use crate::auth::models::Identity;
use crate::business::metadata::{OrganizationId, UserId};
use crate::reporting::{errors::ReportError, models::*, service};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, get, web};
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

/// GET /api/v1/reports/inventory/stock?org_id=<uuid>
/// Returns current stock by outlet and product
#[get("/inventory/stock")]
async fn inventory_stock(
    pool: web::Data<PgPool>,
    org_id: web::Query<OrganizationId>,
    req: HttpRequest,
) -> Result<HttpResponse, ReportError> {
    // IAM check for report.view permission
    let identity = req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or_else(|| ReportError::Unauthorized("Authentication required".into()))?;

    let allowed = crate::iam::service::can(
        &pool,
        UserId(identity.user_id),
        org_id.into_inner(),
        "report.view",
    )
    .await?;

    if !allowed {
        return Err(ReportError::Unauthorized(
            "report.view permission required".into(),
        ));
    }

    let stock = service::get_inventory_stock(&pool).await?;
    Ok(HttpResponse::Ok().json(stock))
}

/// GET /api/v1/reports/complaints/summary?org_id=<uuid>
/// Returns complaint counts by status
#[get("/complaints/summary")]
async fn complaint_summary(
    pool: web::Data<PgPool>,
    org_id: web::Query<OrganizationId>,
    req: HttpRequest,
) -> Result<HttpResponse, ReportError> {
    // IAM check for report.view permission
    let identity = req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or_else(|| ReportError::Unauthorized("Authentication required".into()))?;

    let allowed = crate::iam::service::can(
        &pool,
        UserId(identity.user_id),
        org_id.into_inner(),
        "report.view",
    )
    .await?;

    if !allowed {
        return Err(ReportError::Unauthorized(
            "report.view permission required".into(),
        ));
    }

    let summary = service::get_complaint_summary(&pool).await?;
    Ok(HttpResponse::Ok().json(summary))
}

/// GET /api/v1/reports/complaints?org_id=<uuid>
/// Returns paginated complaint list with optional filters
#[get("/complaints")]
async fn complaint_list(
    pool: web::Data<PgPool>,
    query: web::Query<ComplaintFiltersWithOrg>,
    req: HttpRequest,
) -> Result<HttpResponse, ReportError> {
    // IAM check for report.view permission
    let identity = req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or_else(|| ReportError::Unauthorized("Authentication required".into()))?;

    let allowed =
        crate::iam::service::can(&pool, UserId(identity.user_id), query.org_id, "report.view")
            .await?;

    if !allowed {
        return Err(ReportError::Unauthorized(
            "report.view permission required".into(),
        ));
    }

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
#[get("/warranty/summary")]
async fn warranty_summary(
    pool: web::Data<PgPool>,
    org_id: web::Query<OrganizationId>,
    req: HttpRequest,
) -> Result<HttpResponse, ReportError> {
    // IAM check for report.view permission
    let identity = req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or_else(|| ReportError::Unauthorized("Authentication required".into()))?;

    let allowed = crate::iam::service::can(
        &pool,
        UserId(identity.user_id),
        org_id.into_inner(),
        "report.view",
    )
    .await?;

    if !allowed {
        return Err(ReportError::Unauthorized(
            "report.view permission required".into(),
        ));
    }

    let summary = service::get_warranty_summary(&pool).await?;
    Ok(HttpResponse::Ok().json(summary))
}

/// GET /api/v1/reports/assets/failure-rate?org_id=<uuid>
/// Returns failure rate per product
#[get("/assets/failure-rate")]
async fn asset_failure_rate(
    pool: web::Data<PgPool>,
    org_id: web::Query<OrganizationId>,
    req: HttpRequest,
) -> Result<HttpResponse, ReportError> {
    // IAM check for report.view permission
    let identity = req
        .extensions()
        .get::<Identity>()
        .cloned()
        .ok_or_else(|| ReportError::Unauthorized("Authentication required".into()))?;

    let allowed = crate::iam::service::can(
        &pool,
        UserId(identity.user_id),
        org_id.into_inner(),
        "report.view",
    )
    .await?;

    if !allowed {
        return Err(ReportError::Unauthorized(
            "report.view permission required".into(),
        ));
    }

    let rates = service::get_asset_failure_rate(&pool).await?;
    Ok(HttpResponse::Ok().json(rates))
}
