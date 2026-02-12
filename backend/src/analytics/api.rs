use crate::analytics::{errors::AnalyticsError, models::*, service};
use crate::business::metadata::OrganizationId;
use crate::common::validation::ValidatedQuery;
use actix_web::{HttpResponse, web};
use sqlx::PgPool;

pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::iam::models::PermissionKey;
    use crate::middleware::PermissionGuard;

    cfg.service(
        web::scope("/analytics")
            .service(
                web::resource("/warranty-trend")
                    .route(web::get().to(get_warranty_trends))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/sales-trend")
                    .route(web::get().to(get_sales_trends))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/top-outlets")
                    .route(web::get().to(get_top_outlets))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/complaint-trend")
                    .route(web::get().to(get_complaint_trends))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            )
            .service(
                web::resource("/top-products")
                    .route(web::get().to(get_top_products))
                    .wrap(PermissionGuard::new(PermissionKey::ReportsView)),
            ),
    );
}

async fn get_warranty_trends(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<DateRangeQuery>,
    org_id_ext: Option<web::ReqData<OrganizationId>>,
) -> Result<HttpResponse, AnalyticsError> {
    let org_id = org_id_ext.map(|o| o.into_inner());
    let result = service::get_warranty_trends(&pool, query.0, org_id).await?;
    Ok(HttpResponse::Ok().json(result))
}

async fn get_sales_trends(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<DateRangeQuery>,
    org_id_ext: Option<web::ReqData<OrganizationId>>,
) -> Result<HttpResponse, AnalyticsError> {
    let org_id = org_id_ext.map(|o| o.into_inner());
    let result = service::get_sales_trends(&pool, query.0, org_id).await?;
    Ok(HttpResponse::Ok().json(result))
}

async fn get_top_outlets(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<DateRangeQuery>,
    org_id_ext: Option<web::ReqData<OrganizationId>>,
) -> Result<HttpResponse, AnalyticsError> {
    let org_id = org_id_ext.map(|o| o.into_inner());
    let result = service::get_top_outlets(&pool, query.0, org_id).await?;
    Ok(HttpResponse::Ok().json(result))
}

async fn get_complaint_trends(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<DateRangeQuery>,
    org_id_ext: Option<web::ReqData<OrganizationId>>,
) -> Result<HttpResponse, AnalyticsError> {
    let org_id = org_id_ext.map(|o| o.into_inner());
    let result = service::get_complaint_trends(&pool, query.0, org_id).await?;
    Ok(HttpResponse::Ok().json(result))
}

async fn get_top_products(
    pool: web::Data<PgPool>,
    query: ValidatedQuery<DateRangeQuery>,
    org_id_ext: Option<web::ReqData<OrganizationId>>,
) -> Result<HttpResponse, AnalyticsError> {
    let org_id = org_id_ext.map(|o| o.into_inner());
    let result = service::get_top_products(&pool, query.0, org_id).await?;
    Ok(HttpResponse::Ok().json(result))
}
