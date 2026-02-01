use crate::business::metadata::{OutletId, OutletType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct ListOutletsQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub include_deleted: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOutletRequest {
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
}

#[derive(Debug, Deserialize)]
pub struct UpdateOutletRequest {
    pub name: Option<String>,
    pub outlet_type: Option<OutletType>,
    pub phone: Option<String>,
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
}
