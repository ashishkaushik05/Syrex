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

#[derive(Debug, Deserialize)]
pub struct CreateAssetRequest {
    pub product_id: ProductId,
    pub serial_number: String,
    pub manufactured_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct TransferAssetRequest {
    pub to_outlet_id: OutletId,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SellAssetRequest {
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListAssetsQuery {
    pub outlet_id: Option<OutletId>,
    pub product_id: Option<ProductId>,
    pub status: Option<AssetStatus>,
    pub search: Option<String>, // Search by serial number
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAssetRequest {
    pub status: Option<AssetStatus>,
    pub condition: Option<AssetCondition>,
    pub current_outlet_id: Option<OutletId>,
}
