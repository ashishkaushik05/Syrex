use crate::business::metadata::{
    AssetId, ComplaintId, ComplaintRequestType, ComplaintStatus, OutletId,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Complaint domain model
/// Represents a customer complaint about a specific asset
/// Complaint domain model
/// Represents a customer complaint about a specific asset
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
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

use validator::Validate;

/// Create complaint request
#[derive(Debug, Deserialize, Validate, Serialize)]
pub struct CreateComplaintRequest {
    pub asset_id: AssetId,
    pub outlet_id: Option<OutletId>,

    // Customer info
    #[validate(length(min = 1, max = 100))]
    pub customer_name: String,
    #[validate(length(min = 10, max = 15))]
    pub customer_phone: String,
    #[validate(length(min = 10, max = 15))]
    pub alternate_phone: Option<String>,
    #[validate(length(max = 255))]
    pub address: Option<String>,
    #[validate(length(max = 100))]
    pub city: Option<String>,
    #[validate(length(max = 100))]
    pub state: Option<String>,
    #[validate(length(max = 10))]
    pub pincode: Option<String>,

    // Complaint details
    #[validate(length(min = 5, max = 1000))]
    pub description: String,
    pub request_type: ComplaintRequestType,
}

/// Assign engineer request
#[derive(Debug, Deserialize, Validate)]
pub struct AssignEngineerRequest {
    pub assigned_asi: Option<Uuid>,
    pub assigned_engineer: Uuid,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateComplaintRequest {
    #[validate(length(min = 1, max = 100))]
    pub customer_name: Option<String>,
    #[validate(length(min = 10, max = 15))]
    pub customer_phone: Option<String>,
    #[validate(length(min = 10, max = 15))]
    pub alternate_phone: Option<String>,
    #[validate(length(max = 255))]
    pub address: Option<String>,
    #[validate(length(max = 100))]
    pub city: Option<String>,
    #[validate(length(max = 100))]
    pub state: Option<String>,
    #[validate(length(max = 10))]
    pub pincode: Option<String>,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub request_type: Option<ComplaintRequestType>,
}

/// Query parameters for listing complaints
#[derive(Debug, Deserialize, Validate)]
pub struct ListComplaintsQuery {
    pub asset_id: Option<AssetId>,
    pub outlet_id: Option<OutletId>,
    pub status: Option<ComplaintStatus>,
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<i64>,
    #[validate(range(min = 0))]
    pub offset: Option<i64>,
    #[validate(length(max = 100))]
    pub search: Option<String>,
}

use chrono::NaiveDate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateWarrantyFromComplaintRequest {
    pub purchase_date: NaiveDate,
    pub warranty_expiry: NaiveDate,
    #[validate(length(max = 1000))]
    pub notes: Option<String>,
}
