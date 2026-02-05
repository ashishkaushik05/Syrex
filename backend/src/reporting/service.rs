use crate::business::metadata::OrganizationId;
use crate::reporting::{errors::ReportError, models::*, repo};
use sqlx::PgPool;

/// Get inventory stock snapshot
pub async fn get_inventory_stock(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<InventoryStockItem>, i64), ReportError> {
    repo::get_inventory_stock(pool, org_id, limit, offset).await
}

/// Get complaint summary metrics
pub async fn get_complaint_summary(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<ComplaintSummary, ReportError> {
    repo::get_complaint_summary(pool, org_id).await
}

/// List complaints with filters and pagination
pub async fn list_complaints(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
    status: Option<String>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<ComplaintListItem>, i64), ReportError> {
    repo::list_complaints(pool, org_id, status, limit, offset).await
}

/// Get warranty summary metrics
pub async fn get_warranty_summary(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<WarrantySummary, ReportError> {
    repo::get_warranty_summary(pool, org_id).await
}

/// Get asset failure rate by product
pub async fn get_asset_failure_rate(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<AssetFailureRate>, ReportError> {
    repo::get_asset_failure_rate(pool, org_id).await
}

/// Get consolidated dashboard statistics
pub async fn get_dashboard_stats(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<DashboardStats, ReportError> {
    repo::get_dashboard_stats(pool, org_id).await
}

pub async fn get_complaint_trend(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<TrendData>, ReportError> {
    repo::get_complaint_trend(pool, org_id).await
}

pub async fn get_sales_trend(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<TrendData>, ReportError> {
    repo::get_sales_trend(pool, org_id).await
}

pub async fn get_top_products(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
    limit: i64,
) -> Result<Vec<TopEntity>, ReportError> {
    repo::get_top_products(pool, org_id, limit).await
}

pub async fn export_assets(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<AssetExportRow>, ReportError> {
    repo::export_assets(pool, org_id).await
}
