use crate::business::metadata::{AssetId, ComplaintId, OutletId, WarrantyId, WorkflowInstanceId};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Warranty {
    pub id: WarrantyId,
    pub asset_id: AssetId,
    pub complaint_id: Option<ComplaintId>,
    pub outlet_id: OutletId,
    pub workflow_instance_id: WorkflowInstanceId,

    pub customer_name: String,
    pub customer_phone: String,

    pub purchase_date: NaiveDate,
    pub warranty_expiry: NaiveDate,

    pub test_report: Option<serde_json::Value>,
    pub notes: Option<String>,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

use validator::Validate;

#[derive(Debug, Deserialize, Validate, Serialize)]
pub struct CreateWarrantyRequest {
    pub asset_id: AssetId,
    pub outlet_id: OutletId,
    #[validate(length(min = 1, max = 100))]
    pub customer_name: String,
    #[validate(length(min = 10, max = 15))]
    pub customer_phone: String,
    pub purchase_date: NaiveDate,
    pub complaint_id: Option<ComplaintId>,
    pub warranty_expiry: Option<NaiveDate>,
    #[validate(length(max = 1000))]
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct TransitionWarrantyRequest {
    #[validate(length(min = 1, max = 50))]
    pub action_key: String,
    pub org_id: Option<uuid::Uuid>, // Extracted from body if needed by workflow
}

#[derive(Debug, Deserialize, Validate)]
pub struct ListWarrantiesQuery {
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<i64>,
    #[validate(range(min = 0))]
    pub offset: Option<i64>,
    pub outlet_id: Option<OutletId>,
    pub asset_id: Option<AssetId>,
    #[validate(length(max = 100))]
    pub search: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateTestReportRequest {
    pub test_report: serde_json::Value,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ExecuteReplacementRequest {
    pub replacement_asset_id: AssetId,
    #[validate(length(min = 5, max = 255))]
    pub replacement_reason: String,
    #[validate(length(max = 1000))]
    pub notes: Option<String>,
    pub org_id: Option<uuid::Uuid>,
}

#[derive(Debug, Serialize)]
pub struct ExecuteReplacementResponse {
    pub warranty_id: WarrantyId,
    pub old_asset_id: AssetId,
    pub new_asset_id: AssetId,
    pub workflow_state: String,
    pub inventory_movement_id: uuid::Uuid,
    pub message: String,
}
