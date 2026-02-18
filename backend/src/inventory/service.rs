use super::errors::InventoryError;
use super::models::{
    Asset, BatchTransferRequest, CreateAssetRequest, SellAssetRequest, TransferAssetRequest,
};
use super::repo;
use crate::business::metadata::{
    AssetCondition, AssetId, AssetStatus, InventoryMovementType, OutletId, ProductId,
};
use crate::storage::StorageService;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_asset(
    pool: &PgPool,
    storage: &StorageService,
    req: CreateAssetRequest,
    image_data: Option<(Vec<u8>, String)>, // (bytes, filename)
) -> Result<Asset, InventoryError> {
    let mut tx = pool.begin().await?;

    let asset_id = AssetId(Uuid::new_v4());
    let manufactured_at = Utc::now();

    // 1. Create Asset
    let mut asset = repo::create_asset(
        &mut *tx,
        asset_id,
        req.product_id,
        req.serial_number.clone(),
        AssetStatus::InStock, // Default status
        AssetCondition::New,  // Default condition
        req.current_outlet_id,
        manufactured_at,
    )
    .await?;

    // 2. Upload image if provided
    if let Some((data, filename)) = image_data {
        let key = format!("assets/{}/{}", asset_id.0, filename);
        match storage.upload_file(&key, data, "image/jpeg").await {
            Ok(url) => {
                // Update attachments field
                let attachment = serde_json::json!([{
                    "type": "image",
                    "url": url,
                    "filename": filename
                }]);
                asset.attachments = Some(attachment);
            }
            Err(e) => {
                tracing::warn!("Failed to upload asset image: {}", e);
                // Continue without image
            }
        }
    }

    // 3. Ledger Entry (Inward)
    repo::create_ledger_entry(
        &mut *tx,
        asset_id,
        InventoryMovementType::Inward,
        None,                  // From nowhere (Factory)
        req.current_outlet_id, // To outlet (or Warehouse)
        Some("Initial registration".to_string()),
    )
    .await?;

    tx.commit().await?;
    Ok(asset)
}

pub async fn get_asset(
    pool: &PgPool,
    serial_number: &str,
) -> Result<Option<Asset>, InventoryError> {
    Ok(repo::get_asset_by_serial(pool, serial_number).await?)
}

pub async fn transfer_asset(
    pool: &PgPool,
    id: AssetId,
    req: TransferAssetRequest,
) -> Result<Asset, InventoryError> {
    let mut tx = pool.begin().await?;

    // 1. Get current state to know "from" outlet
    let current_asset = repo::get_asset_by_id(&mut *tx, id)
        .await?
        .ok_or(InventoryError::NotFound)?;

    let from_outlet = current_asset.current_outlet_id;

    // Guard: Cannot transfer if Scrapped or Sold
    match current_asset.status {
        AssetStatus::Scrapped | AssetStatus::Sold => {
            return Err(InventoryError::InvalidState(
                "Cannot transfer asset that is sold or scrapped".to_string(),
            ));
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
        req.notes,
    )
    .await?;

    tx.commit().await?;
    Ok(updated_asset)
}

pub async fn mark_sold(
    pool: &PgPool,
    id: AssetId,
    _req: SellAssetRequest,
) -> Result<Asset, InventoryError> {
    let mut tx = pool.begin().await?;

    let current_asset = repo::get_asset_by_id(&mut *tx, id)
        .await?
        .ok_or(InventoryError::NotFound)?;

    // Guard: Cannot sell if already Sold or Scrapped
    match current_asset.status {
        AssetStatus::Sold => {
            return Err(InventoryError::InvalidState(
                "Asset already sold".to_string(),
            ));
        }
        AssetStatus::Scrapped => {
            return Err(InventoryError::InvalidState(
                "Asset is scrapped".to_string(),
            ));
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
        None,
    )
    .await?;

    tx.commit().await?;
    Ok(updated_asset)
}

/// List assets with optional filters and pagination
pub async fn list_assets(
    pool: &PgPool,
    outlet_id: Option<OutletId>,
    product_id: Option<ProductId>,
    status: Option<AssetStatus>,
    search: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Asset>, i64), InventoryError> {
    let limit = limit.unwrap_or(20).min(100);
    let offset = offset.unwrap_or(0);

    repo::list_assets(pool, search, outlet_id, product_id, status, limit, offset)
        .await
        .map_err(InventoryError::from)
}

/// Update asset details (status, condition, location)
pub async fn update_asset(
    pool: &PgPool,
    id: AssetId,
    status: Option<AssetStatus>,
    condition: Option<AssetCondition>,
    current_outlet_id: Option<OutletId>,
) -> Result<Asset, InventoryError> {
    // 1. Verify existence
    let _existing = repo::get_asset_by_id(pool, id)
        .await?
        .ok_or(InventoryError::NotFound)?;

    repo::update_asset(pool, id, status, condition, current_outlet_id)
        .await
        .map_err(InventoryError::from)
}

pub async fn batch_transfer(
    pool: &PgPool,
    req: BatchTransferRequest,
) -> Result<u64, InventoryError> {
    let mut tx = pool.begin().await?;

    // 1. Get assets to check existence and current outlet
    let assets = repo::get_assets_by_ids(&mut *tx, &req.asset_ids).await?;
    if assets.len() != req.asset_ids.len() {
        // Find which one is missing or just generic error
        // Find which one is missing or just generic error
        return Err(InventoryError::NotFound);
    }

    // 2. Prepare ledger entries (we need current outlet for each)
    let entries: Vec<(AssetId, Option<OutletId>)> =
        assets.iter().map(|a| (a.id, a.current_outlet_id)).collect();

    // 3. Update assets
    repo::batch_update_outlet(&mut *tx, &req.asset_ids, req.to_outlet_id).await?;

    // 4. Create ledger entries
    repo::batch_create_ledger_entries(
        &mut *tx,
        entries,
        InventoryMovementType::Transfer,
        Some(req.to_outlet_id),
        req.notes,
    )
    .await?;

    tx.commit().await?;
    Ok(assets.len() as u64)
}

pub async fn batch_delete(
    pool: &PgPool,
    req: crate::inventory::models::BatchDeleteRequest,
) -> Result<u64, InventoryError> {
    let mut tx = pool.begin().await?;

    // 1. Soft delete assets
    let count = repo::batch_delete_assets(&mut *tx, &req.asset_ids).await?;

    tx.commit().await?;
    Ok(count)
}

pub async fn batch_create_assets(
    pool: &PgPool,
    req: crate::inventory::models::BatchCreateAssetsRequest,
) -> Result<usize, InventoryError> {
    let mut tx = pool.begin().await?;
    let mut created_count = 0;
    let manufactured_at = Utc::now();

    for asset_req in req.assets {
        let asset_id = AssetId(Uuid::new_v4());

        let status = match asset_req.status {
            Some(s) => serde_json::from_value::<AssetStatus>(serde_json::Value::String(s))
                .unwrap_or(AssetStatus::InStock),
            None => AssetStatus::InStock,
        };

        let condition = match asset_req.condition {
            Some(s) => serde_json::from_value::<AssetCondition>(serde_json::Value::String(s))
                .unwrap_or(AssetCondition::New),
            None => AssetCondition::New,
        };

        // 1. Create Asset
        repo::create_asset(
            &mut *tx,
            asset_id,
            asset_req.product_id,
            asset_req.serial_number,
            status,
            condition,
            req.outlet_id,
            manufactured_at,
        )
        .await?;

        // 2. Ledger Entry (Inward)
        repo::create_ledger_entry(
            &mut *tx,
            asset_id,
            InventoryMovementType::Inward,
            None,          // From nowhere (Factory/Supplier)
            req.outlet_id, // To outlet (or Warehouse)
            Some("Batch registration".to_string()),
        )
        .await?;

        created_count += 1;
    }

    tx.commit().await?;
    Ok(created_count)
}
