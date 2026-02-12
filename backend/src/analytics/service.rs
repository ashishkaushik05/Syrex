use crate::analytics::errors::AnalyticsError;
use crate::analytics::models::*;
use crate::analytics::repo;
use crate::business::metadata::OrganizationId;
use sqlx::PgPool;

pub async fn get_warranty_trends(
    pool: &PgPool,
    query: DateRangeQuery,
    org_id: Option<OrganizationId>,
) -> Result<Vec<WarrantyTrendMetric>, AnalyticsError> {
    let start_date = query
        .start_date
        .unwrap_or_else(|| chrono::Utc::now().naive_utc().date() - chrono::Duration::days(30));
    let end_date = query
        .end_date
        .unwrap_or_else(|| chrono::Utc::now().naive_utc().date());

    // Prefer org_id from argument (Middleware), fallback to query if present
    let effective_org_id = org_id.or(query.org_id);

    repo::get_warranty_trends(pool, start_date, end_date, effective_org_id)
        .await
        .map_err(AnalyticsError::DatabaseError)
}

pub async fn get_top_outlets(
    pool: &PgPool,
    query: DateRangeQuery,
    org_id: Option<OrganizationId>,
) -> Result<Vec<TopOutletMetric>, AnalyticsError> {
    let start_date = query
        .start_date
        .unwrap_or_else(|| chrono::Utc::now().naive_utc().date() - chrono::Duration::days(30));
    let end_date = query
        .end_date
        .unwrap_or_else(|| chrono::Utc::now().naive_utc().date());

    let effective_org_id = org_id.or(query.org_id);

    repo::get_top_outlets(pool, 10, start_date, end_date, effective_org_id)
        .await
        .map_err(AnalyticsError::DatabaseError)
}

pub async fn get_sales_trends(
    pool: &PgPool,
    query: DateRangeQuery,
    org_id: Option<OrganizationId>,
) -> Result<Vec<PeriodTrendMetric>, AnalyticsError> {
    let effective_org_id = org_id.or(query.org_id);
    repo::get_sales_trends(pool, effective_org_id)
        .await
        .map_err(AnalyticsError::DatabaseError)
}

pub async fn get_complaint_trends(
    pool: &PgPool,
    query: DateRangeQuery,
    org_id: Option<OrganizationId>,
) -> Result<Vec<PeriodTrendMetric>, AnalyticsError> {
    let effective_org_id = org_id.or(query.org_id);
    repo::get_complaint_trends(pool, effective_org_id)
        .await
        .map_err(AnalyticsError::DatabaseError)
}

pub async fn get_top_products(
    pool: &PgPool,
    _query: DateRangeQuery, // Ignored for now, or could use for future date filtering
    org_id: Option<OrganizationId>,
) -> Result<Vec<TopProductMetric>, AnalyticsError> {
    let effective_org_id = org_id.or(_query.org_id);
    repo::get_top_products(pool, 10, effective_org_id)
        .await
        .map_err(AnalyticsError::DatabaseError)
}
