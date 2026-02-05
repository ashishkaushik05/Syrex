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

#[derive(Debug, Deserialize, Validate)]
pub struct CreateWarrantyRequest {
    pub asset_id: AssetId,
    pub outlet_id: OutletId,
    #[validate(length(min = 1, max = 100))]
    pub customer_name: String,
    #[validate(length(min = 10, max = 15))]
    pub customer_phone: String,
    pub purchase_date: NaiveDate,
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
