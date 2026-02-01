use super::models::{Asset, CreateAssetRequest, SellAssetRequest, TransferAssetRequest};
use super::repo;
use crate::business::metadata::{
    AssetCondition, AssetId, AssetStatus, InventoryMovementType, OutletId, ProductId,
};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_asset(pool: &PgPool, req: CreateAssetRequest) -> Result<Asset, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let asset_id = AssetId(Uuid::new_v4());
    let manufactured_at = req.manufactured_at.unwrap_or_else(Utc::now);

    // 1. Create Asset
    let asset = repo::create_asset(
        &mut *tx,
        asset_id,
        req.product_id,
        req.serial_number,
        AssetStatus::InStock, // Default status
        AssetCondition::New,  // Default condition
        manufactured_at,
    )
    .await?;

    // 2. Ledger Entry (Inward)
    repo::create_ledger_entry(
        &mut *tx,
        asset_id,
        InventoryMovementType::Inward,
        None, // From nowhere (Factory)
        None, // To nowhere (Warehouse/Stock)
        Some("Initial registration".to_string()),
    )
    .await?;

    tx.commit().await?;
    Ok(asset)
}

pub async fn get_asset(pool: &PgPool, serial_number: &str) -> Result<Option<Asset>, sqlx::Error> {
    repo::get_asset_by_serial(pool, serial_number).await
}

pub async fn transfer_asset(
    pool: &PgPool,
    id: AssetId,
    req: TransferAssetRequest,
) -> Result<Asset, sqlx::Error> {
    let mut tx = pool.begin().await?;

    // 1. Get current state to know "from" outlet
    let current_asset = repo::get_asset_by_id(&mut *tx, id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;

    let from_outlet = current_asset.current_outlet_id;

    // Guard: Cannot transfer if Scrapped or Sold
    match current_asset.status {
        AssetStatus::Scrapped | AssetStatus::Sold => {
            return Err(sqlx::Error::Decode("Asset is sold or scrapped".into()));
        }
        _ => {}
    }

    // 2. Update Asset
    let updated_asset = repo::update_asset_status(
        &mut *tx,
        id,
        AssetStatus::InStock, // Reset to InStock at new location
        Some(req.to_outlet_id),
    )
    .await?;

    // 3. Ledger Entry (Adjustment/Transfer)
    repo::create_ledger_entry(
        &mut *tx,
        id,
        InventoryMovementType::Adjustment,
        from_outlet,
        Some(req.to_outlet_id),
        req.note,
    )
    .await?;

    tx.commit().await?;
    Ok(updated_asset)
}

pub async fn mark_sold(
    pool: &PgPool,
    id: AssetId,
    req: SellAssetRequest,
) -> Result<Asset, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let current_asset = repo::get_asset_by_id(&mut *tx, id)
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;

    // Guard: Cannot sell if already Sold or Scrapped
    match current_asset.status {
        AssetStatus::Sold => {
            return Err(sqlx::Error::Decode("Asset already sold".into()));
        }
        AssetStatus::Scrapped => {
            return Err(sqlx::Error::Decode("Asset is scrapped".into()));
        }
        _ => {}
    }

    // 1. Update Asset
    let updated_asset = repo::update_asset_status(
        &mut *tx,
        id,
        AssetStatus::Sold,
        current_asset.current_outlet_id, // Outlet doesn't change, just status
    )
    .await?;

    // 2. Ledger Entry (Outward)
    repo::create_ledger_entry(
        &mut *tx,
        id,
        InventoryMovementType::Outward,
        current_asset.current_outlet_id,
        None, // To customer (external)
        req.note,
    )
    .await?;

    tx.commit().await?;
    Ok(updated_asset)
}
