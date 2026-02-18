use crate::business::metadata::{
    AssetCondition, AssetId, AssetStatus, InventoryMovementType, OutletId, ProductId,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use validator::Validate;

// Database row types
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Asset {
    pub id: AssetId,
    pub product_id: ProductId,
    pub serial_number: String,
    pub status: AssetStatus,
    pub condition: AssetCondition,
    pub current_outlet_id: Option<OutletId>,
    pub manufactured_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub attachments: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct LedgerEntry {
    pub id: uuid::Uuid,
    pub asset_id: AssetId,
    pub movement_type: InventoryMovementType,
    pub from_outlet_id: Option<OutletId>,
    pub to_outlet_id: Option<OutletId>,

    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

// Request types
#[derive(Debug, Deserialize, Validate)]
pub struct CreateAssetRequest {
    pub product_id: ProductId,
    pub serial_number: String,
    pub current_outlet_id: Option<OutletId>,
    pub manufactured_at: Option<DateTime<Utc>>,
    // Image handled separately in multipart
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateAssetRequest {
    pub serial_number: Option<String>,
    pub status: Option<String>,
    pub condition: Option<String>,
    pub current_outlet_id: Option<OutletId>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct TransferAssetRequest {
    pub to_outlet_id: OutletId,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BatchTransferRequest {
    pub asset_ids: Vec<AssetId>,
    pub to_outlet_id: OutletId,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BatchDeleteRequest {
    pub asset_ids: Vec<AssetId>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SellAssetRequest {
    pub customer_phone: String,
    pub customer_name: Option<String>,
    pub sale_date: Option<chrono::NaiveDate>,
    pub sale_price: Option<rust_decimal::Decimal>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ListAssetsQuery {
    pub outlet_id: Option<OutletId>,
    pub product_id: Option<ProductId>,
    pub status: Option<String>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct BatchCreateAssetItem {
    pub product_id: ProductId,
    pub serial_number: String,
    pub status: Option<String>,
    pub condition: Option<String>,
    pub purchase_price: Option<f64>,   // Ignored for now if not in DB
    pub purchase_date: Option<String>, // Ignored for now
}

#[derive(Debug, Deserialize, Validate)]
pub struct BatchCreateAssetsRequest {
    pub outlet_id: Option<OutletId>,
    #[validate(length(min = 1))]
    pub assets: Vec<BatchCreateAssetItem>,
}
