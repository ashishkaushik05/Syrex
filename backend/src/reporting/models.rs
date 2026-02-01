use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Inventory stock by outlet and product
#[derive(Debug, Serialize, Deserialize)]
pub struct InventoryStockItem {
    pub outlet_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i64,
}

/// Complaint metrics summary
#[derive(Debug, Serialize, Deserialize)]
pub struct ComplaintSummary {
    pub total: i64,
    pub open: i64,
    pub assigned: i64,
    pub resolved: i64,
    pub closed: i64,
}

/// Lightweight complaint list item for dashboards
#[derive(Debug, Serialize, Deserialize)]
pub struct ComplaintListItem {
    pub id: Uuid,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub outlet_id: Option<Uuid>,
    pub asset_id: Option<Uuid>,
}

/// Warranty metrics summary
#[derive(Debug, Serialize, Deserialize)]
pub struct WarrantySummary {
    pub total: i64,
    pub approved: i64,
    pub rejected: i64,
    pub in_progress: i64,
    pub avg_resolution_time_hours: Option<f64>,
}

/// Asset failure rate by product
#[derive(Debug, Serialize, Deserialize)]
pub struct AssetFailureRate {
    pub product_id: Uuid,
    pub failures: i64,
    pub total_assets: i64,
    pub failure_rate: f64,
}

/// Pagination parameters
#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    50
}

/// Complaint filter parameters
#[derive(Debug, Deserialize)]
pub struct ComplaintFilters {
    pub status: Option<String>,
    #[serde(flatten)]
    pub pagination: PaginationParams,
}

/// Complaint filter parameters with organization context
#[derive(Debug, Deserialize)]
pub struct ComplaintFiltersWithOrg {
    pub org_id: crate::business::metadata::OrganizationId,
    pub status: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}
