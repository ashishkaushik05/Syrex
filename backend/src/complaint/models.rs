use crate::business::metadata::{
    AssetId, ComplaintId, ComplaintRequestType, ComplaintStatus, OutletId,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Complaint domain model
/// Represents a customer complaint about a specific asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Complaint {
    pub id: ComplaintId,
    pub asset_id: AssetId,
    pub outlet_id: Option<OutletId>,

    // Customer snapshot (immutable)
    pub customer_name: String,
    pub customer_phone: String,
    pub alternate_phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub pincode: Option<String>,

    // Complaint details
    pub description: String,
    pub request_type: ComplaintRequestType,

    // Assignment
    pub assigned_asi: Option<Uuid>,
    pub assigned_engineer: Option<Uuid>,

    // Lifecycle
    pub status: ComplaintStatus,

    // Timestamps
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Create complaint request
#[derive(Debug, Deserialize)]
pub struct CreateComplaintRequest {
    pub asset_id: AssetId,
    pub outlet_id: Option<OutletId>,

    // Customer info
    pub customer_name: String,
    pub customer_phone: String,
    pub alternate_phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub pincode: Option<String>,

    // Complaint details
    pub description: String,
    pub request_type: ComplaintRequestType,
}

/// Assign engineer request
#[derive(Debug, Deserialize)]
pub struct AssignEngineerRequest {
    pub assigned_asi: Option<Uuid>,
    pub assigned_engineer: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct UpdateComplaintRequest {
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub alternate_phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub pincode: Option<String>,
    pub description: Option<String>,
    pub request_type: Option<ComplaintRequestType>,
}

/// Query parameters for listing complaints
#[derive(Debug, Deserialize)]
pub struct ListComplaintsQuery {
    pub asset_id: Option<AssetId>,
    pub outlet_id: Option<OutletId>,
    pub status: Option<ComplaintStatus>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
