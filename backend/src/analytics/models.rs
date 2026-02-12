use crate::business::metadata::{OrganizationId, OutletId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct DateRangeQuery {
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    pub org_id: Option<OrganizationId>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct WarrantyTrendMetric {
    pub date: chrono::NaiveDate,
    pub count: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PeriodTrendMetric {
    pub period: String,
    pub count: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct TopOutletMetric {
    pub outlet_id: OutletId,
    pub outlet_name: String,
    pub warranty_count: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct TopProductMetric {
    pub id: Uuid,
    pub name: String,
    pub count: i64,
}
