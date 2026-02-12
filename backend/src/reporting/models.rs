use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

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

/// Inventory report query
#[derive(Debug, Deserialize, Validate)]
pub struct InventoryStockQuery {
    pub org_id: Option<crate::business::metadata::OrganizationId>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TrendData {
    pub period: String,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TopEntity {
    pub id: Uuid,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AnalyticsQuery {
    pub org_id: Option<crate::business::metadata::OrganizationId>,
    pub period: Option<String>, // e.g., "month", "year" - logic controlled in repo
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AssetExportRow {
    pub id: Uuid,
    pub serial_number: String,
    pub product_name: String,
    pub status: String,
    pub outlet_name: Option<String>,
    pub condition: String,
    pub manufactured_at: chrono::DateTime<chrono::Utc>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Generic report query with optional org_id filter
#[derive(Debug, Deserialize, Validate)]
pub struct ReportQuery {
    pub org_id: Option<crate::business::metadata::OrganizationId>,
}

/// Complaint list query with pagination and filters
#[derive(Debug, Deserialize, Validate)]
pub struct ComplaintListQuery {
    pub org_id: Option<crate::business::metadata::OrganizationId>,
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Consolidated dashboard statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct DashboardStats {
    pub total_assets: i64,
    pub total_outlets: i64,
    pub open_complaints: i64,
    pub pending_warranties: i64,
    pub low_stock_items: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ComplaintExportRow {
    pub id: Uuid,
    pub description: String,
    pub status: String,
    pub customer_phone: String,
    pub asset_serial_number: Option<String>,
    pub outlet_name: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct WarrantyExportRow {
    pub id: Uuid,
    pub warranty_ref_no: Option<String>,
    pub status: String,
    pub customer_phone: Option<String>,
    pub asset_serial_number: String,
    pub outlet_name: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct AuditExportRow {
    pub id: Uuid,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub actor_id: Uuid,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
