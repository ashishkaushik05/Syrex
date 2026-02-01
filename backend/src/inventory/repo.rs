use super::models::{Asset, LedgerEntry};
use crate::business::metadata::{
    AssetCondition, AssetId, AssetStatus, InventoryMovementType, OutletId, ProductId,
};
use chrono::{DateTime, Utc};
use sqlx::{Executor, Postgres};
use uuid::Uuid;

pub async fn create_asset<'e, E>(
    executor: E,
    id: AssetId,
    product_id: ProductId,
    serial_number: String,
    status: AssetStatus,
    condition: AssetCondition,
    manufactured_at: DateTime<Utc>,
) -> Result<Asset, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as!(
        Asset,
        r#"
        INSERT INTO assets (
            id, product_id, serial_number, status, condition, manufactured_at
        )
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING
            id as "id: AssetId",
            product_id as "product_id: ProductId",
            serial_number,
            status as "status: AssetStatus",
            condition as "condition: AssetCondition",
            current_outlet_id as "current_outlet_id: OutletId",
            manufactured_at,
            created_at,
            updated_at,
            attachments
        "#,
        id.0,
        product_id.0,
        serial_number,
        status as AssetStatus,
        condition as AssetCondition,
        manufactured_at
    )
    .fetch_one(executor)
    .await
}

pub async fn get_asset_by_id<'e, E>(executor: E, id: AssetId) -> Result<Option<Asset>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as!(
        Asset,
        r#"
        SELECT
            id as "id: AssetId",
            product_id as "product_id: ProductId",
            serial_number,
            status as "status: AssetStatus",
            condition as "condition: AssetCondition",
            current_outlet_id as "current_outlet_id: OutletId",
            manufactured_at,
            created_at,
            updated_at,
            attachments
        FROM assets
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(executor)
    .await
}

pub async fn get_asset_by_serial<'e, E>(
    executor: E,
    serial_number: &str,
) -> Result<Option<Asset>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as!(
        Asset,
        r#"
        SELECT
            id as "id: AssetId",
            product_id as "product_id: ProductId",
            serial_number,
            status as "status: AssetStatus",
            condition as "condition: AssetCondition",
            current_outlet_id as "current_outlet_id: OutletId",
            manufactured_at,
            created_at,
            updated_at,
            attachments
        FROM assets
        WHERE serial_number = $1
        "#,
        serial_number
    )
    .fetch_optional(executor)
    .await
}

pub async fn update_asset_status<'e, E>(
    executor: E,
    id: AssetId,
    status: AssetStatus,
    current_outlet_id: Option<OutletId>,
) -> Result<Asset, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as!(
        Asset,
        r#"
        UPDATE assets
        SET status = $1, current_outlet_id = $2, updated_at = NOW()
        WHERE id = $3
        RETURNING
            id as "id: AssetId",
            product_id as "product_id: ProductId",
            serial_number,
            status as "status: AssetStatus",
            condition as "condition: AssetCondition",
            current_outlet_id as "current_outlet_id: OutletId",
            manufactured_at,
            created_at,
            updated_at,
            attachments
        "#,
        status as AssetStatus,
        current_outlet_id.map(|o| o.0),
        id.0
    )
    .fetch_one(executor)
    .await
}

pub async fn create_ledger_entry<'e, E>(
    executor: E,
    asset_id: AssetId,
    movement_type: InventoryMovementType,
    from_outlet_id: Option<OutletId>,
    to_outlet_id: Option<OutletId>,
    note: Option<String>,
) -> Result<LedgerEntry, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let id = Uuid::new_v4();
    sqlx::query_as!(
        LedgerEntry,
        r#"
        INSERT INTO inventory_ledger (
            id, asset_id, movement_type, from_outlet_id, to_outlet_id, note
        )
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING
            id,
            asset_id as "asset_id: AssetId",
            movement_type as "movement_type: InventoryMovementType",
            from_outlet_id as "from_outlet_id: OutletId",
            to_outlet_id as "to_outlet_id: OutletId",
            note,
            created_at
        "#,
        id,
        asset_id.0,
        movement_type as InventoryMovementType,
        from_outlet_id.map(|o| o.0),
        to_outlet_id.map(|o| o.0),
        note
    )
    .fetch_one(executor)
    .await
}
