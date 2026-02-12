use crate::business::metadata::{OrganizationId, OutletId, OutletType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Outlet {
    pub id: OutletId,
    pub name: String,
    pub outlet_type: OutletType,
    pub phone: String,
    pub email: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub pincode: Option<String>,
    pub pan_number: Option<String>,
    pub gst_number: Option<String>,
    pub aadhar_number: Option<String>,
    pub brand_name: Option<String>,
    pub sales_person_name: Option<String>,
    pub sales_person_number: Option<String>,
    pub account_holder_name: Option<String>,
    pub bank_name: Option<String>,
    pub bank_branch_name: Option<String>,
    pub bank_account_number: Option<String>,
    pub ifsc_code: Option<String>,
    pub account_type: Option<String>,
    pub parent_id: Option<OutletId>,
    pub org_id: Option<OrganizationId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct ListOutletsQuery {
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<i64>,
    #[validate(range(min = 0))]
    pub offset: Option<i64>,
    pub include_deleted: Option<bool>,
    pub search: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOutletRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    pub outlet_type: OutletType,
    #[validate(length(min = 10, max = 15))]
    pub phone: String,
    #[validate(email)]
    pub email: Option<String>,
    #[validate(length(max = 500))]
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    #[validate(length(equal = 6))]
    pub pincode: Option<String>,
    #[validate(length(equal = 10))]
    pub pan_number: Option<String>,
    #[validate(length(min = 15, max = 15))]
    pub gst_number: Option<String>,
    #[validate(length(equal = 12))]
    pub aadhar_number: Option<String>,
    pub brand_name: Option<String>,
    pub sales_person_name: Option<String>,
    pub sales_person_number: Option<String>,
    pub account_holder_name: Option<String>,
    pub bank_name: Option<String>,
    pub bank_branch_name: Option<String>,
    pub bank_account_number: Option<String>,
    pub ifsc_code: Option<String>,
    pub account_type: Option<String>,
    pub parent_id: Option<OutletId>,
    pub org_id: Option<OrganizationId>,
}

#[derive(Debug, Deserialize, Validate, Clone)]
pub struct UpdateOutletRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    pub outlet_type: Option<OutletType>,
    #[validate(length(min = 10, max = 15))]
    pub phone: Option<String>,
    #[validate(email)]
    pub email: Option<String>,
    #[validate(length(max = 500))]
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    #[validate(length(equal = 6))]
    pub pincode: Option<String>,
    #[validate(length(equal = 10))]
    pub pan_number: Option<String>,
    #[validate(length(min = 15, max = 15))]
    pub gst_number: Option<String>,
    #[validate(length(equal = 12))]
    pub aadhar_number: Option<String>,
    pub brand_name: Option<String>,
    pub sales_person_name: Option<String>,
    pub sales_person_number: Option<String>,
    pub account_holder_name: Option<String>,
    pub bank_name: Option<String>,
    pub bank_branch_name: Option<String>,
    pub bank_account_number: Option<String>,
    pub ifsc_code: Option<String>,
    pub account_type: Option<String>,
    pub parent_id: Option<OutletId>,
    pub org_id: Option<OrganizationId>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BatchUpdateOutletRequest {
    pub outlet_ids: Vec<OutletId>,
    #[validate(nested)]
    pub updates: UpdateOutletRequest,
}
