use super::models::{Asset, LedgerEntry};
use crate::business::metadata::{
    AssetCondition, AssetId, AssetStatus, InventoryMovementType, OutletId, ProductId,
};
use chrono::{DateTime, Utc};
use sqlx::{Executor, Postgres, QueryBuilder};
use uuid::Uuid;

pub async fn create_asset<'e, E>(
    executor: E,
    id: AssetId,
    product_id: ProductId,
    serial_number: String,
    status: AssetStatus,
    condition: AssetCondition,
    current_outlet_id: Option<OutletId>,
    manufactured_at: DateTime<Utc>,
) -> Result<Asset, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as!(
        Asset,
        r#"
        INSERT INTO assets (
            id, product_id, serial_number, status, condition, current_outlet_id, manufactured_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7)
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
        current_outlet_id.map(|o| o.0),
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
            note as notes,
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

/// List assets with optional filters and pagination
pub async fn list_assets<'e, E>(
    executor: E,
    search: Option<String>,
    outlet_id: Option<OutletId>,
    product_id: Option<ProductId>,
    status: Option<AssetStatus>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<Asset>, i64), sqlx::Error>
where
    E: Executor<'e, Database = Postgres> + Copy,
{
    let limit = limit.clamp(1, 1000);
    let offset = offset.max(0);

    // First, get the total count with filters
    let mut qb_count = QueryBuilder::new("SELECT COUNT(*) FROM assets WHERE 1=1");

    if let Some(oid) = outlet_id {
        qb_count.push(" AND current_outlet_id = ");
        qb_count.push_bind(oid.0);
    }
    if let Some(pid) = product_id {
        qb_count.push(" AND product_id = ");
        qb_count.push_bind(pid.0);
    }
    if let Some(s) = status {
        qb_count.push(" AND status = ");
        qb_count.push_bind(s.to_string());
    }
    if let Some(ref s) = search {
        qb_count.push(" AND serial_number ILIKE ");
        qb_count.push_bind(format!("%{}%", s));
    }

    let count: i64 = qb_count.build_query_scalar().fetch_one(executor).await?;

    // Then fetch the paginated results
    let mut qb = QueryBuilder::new(
        r#"
        SELECT
            id,
            product_id,
            serial_number,
            status,
            condition,
            current_outlet_id,
            manufactured_at,
            created_at,
            updated_at,
            attachments
        FROM assets
        WHERE 1=1
        "#,
    );

    if let Some(oid) = outlet_id {
        qb.push(" AND current_outlet_id = ");
        qb.push_bind(oid.0);
    }
    if let Some(pid) = product_id {
        qb.push(" AND product_id = ");
        qb.push_bind(pid.0);
    }
    if let Some(s) = status {
        qb.push(" AND status = ");
        qb.push_bind(s.to_string());
    }
    if let Some(ref s) = search {
        qb.push(" AND serial_number ILIKE ");
        qb.push_bind(format!("%{}%", s));
    }

    qb.push(" ORDER BY created_at DESC LIMIT ");
    qb.push_bind(limit);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let assets = qb.build_query_as::<Asset>().fetch_all(executor).await?;

    Ok((assets, count))
}

/// Update asset (status, condition, outlet)
pub async fn update_asset<'e, E>(
    executor: E,
    id: AssetId,
    status: Option<AssetStatus>,
    condition: Option<AssetCondition>,
    current_outlet_id: Option<OutletId>,
) -> Result<Asset, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query_as!(
        Asset,
        r#"
        UPDATE assets
        SET 
            status = COALESCE($1, status),
            condition = COALESCE($2, condition),
            current_outlet_id = COALESCE($3, current_outlet_id),
            updated_at = NOW()
        WHERE id = $4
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
        status.map(|s| s.to_string()),
        condition.map(|c| c.to_string()),
        current_outlet_id.map(|o| o.0),
        id.0
    )
    .fetch_one(executor)
    .await
}

pub async fn get_assets_by_ids<'e, E>(
    executor: E,
    ids: &[AssetId],
) -> Result<Vec<Asset>, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let uuid_ids: Vec<Uuid> = ids.iter().map(|id| id.0).collect();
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
        WHERE id = ANY($1)
        "#,
        &uuid_ids
    )
    .fetch_all(executor)
    .await
}

pub async fn batch_update_outlet<'e, E>(
    executor: E,
    ids: &[AssetId],
    to_outlet_id: OutletId,
) -> Result<u64, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let uuid_ids: Vec<Uuid> = ids.iter().map(|id| id.0).collect();
    let result = sqlx::query!(
        "UPDATE assets SET current_outlet_id = $1, updated_at = NOW() WHERE id = ANY($2)",
        to_outlet_id.0,
        &uuid_ids
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub async fn batch_create_ledger_entries<'e, E>(
    executor: E,
    entries: Vec<(AssetId, Option<OutletId>)>, // (asset_id, from_outlet_id)
    movement_type: InventoryMovementType,
    to_outlet_id: Option<OutletId>,
    note: Option<String>,
) -> Result<u64, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    // Unzip data for bulk insert
    let mut ids = Vec::with_capacity(entries.len());
    let mut asset_ids = Vec::with_capacity(entries.len());
    let mut from_ids = Vec::with_capacity(entries.len());
    let mut to_ids = Vec::with_capacity(entries.len());
    let mut types = Vec::with_capacity(entries.len());
    let mut notes = Vec::with_capacity(entries.len());

    for (aid, from_oid) in entries {
        ids.push(Uuid::new_v4());
        asset_ids.push(aid.0);
        from_ids.push(from_oid.map(|o| o.0)); // Option<Uuid>
        to_ids.push(to_outlet_id.map(|o| o.0));
        types.push(movement_type.to_string());
        notes.push(note.clone());
    }

    let result = sqlx::query!(
        r#"
        INSERT INTO inventory_ledger (
            id, asset_id, movement_type, from_outlet_id, to_outlet_id, note
        )
        SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::text[], $4::uuid[], $5::uuid[], $6::text[])
        "#,
        &ids,
        &asset_ids,
        &types,
        &from_ids as &[Option<Uuid>],
        &to_ids as &[Option<Uuid>],
        &notes as &[Option<String>]
    )
    .execute(executor)
    .await?;

    Ok(result.rows_affected())
}

pub async fn batch_delete_assets<'e, E>(executor: E, ids: &[AssetId]) -> Result<u64, sqlx::Error>
where
    E: Executor<'e, Database = Postgres>,
{
    let uuid_ids: Vec<Uuid> = ids.iter().map(|id| id.0).collect();
    let result = sqlx::query!(
        "UPDATE assets SET deleted_at = NOW(), updated_at = NOW() WHERE id = ANY($1)",
        &uuid_ids
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}
