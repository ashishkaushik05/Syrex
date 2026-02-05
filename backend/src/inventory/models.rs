use crate::business::metadata::{
    AssetCondition, AssetId, AssetStatus, InventoryMovementType, OutletId, ProductId,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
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
    pub attachments: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub id: Uuid,
    pub asset_id: AssetId,
    pub movement_type: InventoryMovementType,
    pub from_outlet_id: Option<OutletId>,
    pub to_outlet_id: Option<OutletId>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
}

use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateAssetRequest {
    pub product_id: ProductId,
    #[validate(length(min = 1, max = 100))]
    pub serial_number: String,
    pub manufactured_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct TransferAssetRequest {
    pub to_outlet_id: OutletId,
    #[validate(length(max = 500))]
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SellAssetRequest {
    #[validate(length(max = 500))]
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ListAssetsQuery {
    pub outlet_id: Option<OutletId>,
    pub product_id: Option<ProductId>,
    pub status: Option<AssetStatus>,
    #[validate(length(max = 50))]
    pub search: Option<String>, // Search by serial number
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<i64>,
    #[validate(range(min = 0))]
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateAssetRequest {
    pub status: Option<AssetStatus>,
    pub condition: Option<AssetCondition>,
    pub current_outlet_id: Option<OutletId>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BatchTransferRequest {
    #[validate(length(min = 1, max = 100))] // Limit batch size
    pub asset_ids: Vec<AssetId>,
    pub to_outlet_id: OutletId,
    #[validate(length(max = 500))]
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BatchDeleteRequest {
    #[validate(length(min = 1, max = 100))]
    pub asset_ids: Vec<AssetId>,
}
