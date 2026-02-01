use crate::reporting::{errors::ReportError, models::*, repo};
use sqlx::PgPool;

/// Get inventory stock snapshot
pub async fn get_inventory_stock(pool: &PgPool) -> Result<Vec<InventoryStockItem>, ReportError> {
    repo::get_inventory_stock(pool).await
}

/// Get complaint summary metrics
pub async fn get_complaint_summary(pool: &PgPool) -> Result<ComplaintSummary, ReportError> {
    repo::get_complaint_summary(pool).await
}

/// List complaints with filters and pagination
pub async fn list_complaints(
    pool: &PgPool,
    filters: ComplaintFilters,
) -> Result<Vec<ComplaintListItem>, ReportError> {
    repo::list_complaints(
        pool,
        filters.status,
        filters.pagination.limit,
        filters.pagination.offset,
    )
    .await
}

/// Get warranty summary metrics
pub async fn get_warranty_summary(pool: &PgPool) -> Result<WarrantySummary, ReportError> {
    repo::get_warranty_summary(pool).await
}

/// Get asset failure rate by product
pub async fn get_asset_failure_rate(pool: &PgPool) -> Result<Vec<AssetFailureRate>, ReportError> {
    repo::get_asset_failure_rate(pool).await
}
