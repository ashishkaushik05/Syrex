use super::models::{CreateWarrantyRequest, Warranty};
use crate::business::metadata::{WarrantyId, WorkflowInstanceId};
use sqlx::{PgPool, Postgres, QueryBuilder, Transaction, query_as};

pub async fn get_warranty_by_complaint_id(
    pool: &PgPool,
    complaint_id: crate::business::metadata::ComplaintId,
) -> Result<Option<Warranty>, sqlx::Error> {
    query_as!(
        Warranty,
        r#"
        SELECT 
            id as "id: _",
            asset_id as "asset_id: _",
            complaint_id as "complaint_id: _",
            outlet_id as "outlet_id: _",
            workflow_instance_id as "workflow_instance_id: _",
            customer_name, customer_phone,
            purchase_date, warranty_expiry,
            test_report, notes,
            created_at, updated_at
        FROM warranties
        WHERE complaint_id = $1
        LIMIT 1
        "#,
        complaint_id.0
    )
    .fetch_optional(pool)
    .await
}

pub async fn update_test_report(
    pool: &PgPool,
    id: WarrantyId,
    test_report: serde_json::Value,
) -> Result<Warranty, sqlx::Error> {
    query_as!(
        Warranty,
        r#"
        UPDATE warranties
        SET test_report = $1, updated_at = NOW()
        WHERE id = $2
        RETURNING 
            id as "id: _",
            asset_id as "asset_id: _",
            complaint_id as "complaint_id: _",
            outlet_id as "outlet_id: _",
            workflow_instance_id as "workflow_instance_id: _",
            customer_name, customer_phone,
            purchase_date, warranty_expiry,
            test_report, notes,
            created_at, updated_at
        "#,
        test_report,
        id.0
    )
    .fetch_one(pool)
    .await
}

pub async fn execute_replacement_tx(
    tx: &mut Transaction<'_, Postgres>,
    warranty_id: WarrantyId,
    complaint_id: Option<crate::business::metadata::ComplaintId>,
    old_asset_id: crate::business::metadata::AssetId,
    new_asset_id: crate::business::metadata::AssetId,
    notes: Option<String>,
    _created_by: Option<uuid::Uuid>,
) -> Result<uuid::Uuid, sqlx::Error> {
    tracing::info!(
        "Executing replacement: warranty_id={:?}, complaint_id={:?}, old_asset={:?}, new_asset={:?}",
        warranty_id,
        complaint_id,
        old_asset_id,
        new_asset_id
    );
    // 1. Update old asset to scrapped
    sqlx::query!(
        "UPDATE assets SET status = 'scrapped', condition = 'scrapped', updated_at = NOW() WHERE id = $1",
        old_asset_id.0
    )
    .execute(&mut **tx)
    .await?;

    // 2. Update new asset to sold
    sqlx::query!(
        "UPDATE assets SET status = 'sold', updated_at = NOW() WHERE id = $1",
        new_asset_id.0
    )
    .execute(&mut **tx)
    .await?;

    // 3. Update complaint status if exists
    if let Some(cid) = complaint_id {
        sqlx::query!(
            "UPDATE complaints SET status = 'resolved', updated_at = NOW() WHERE id = $1",
            cid.0
        )
        .execute(&mut **tx)
        .await?;
    }

    // 3. Create inventory movement
    let movement_id = uuid::Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO inventory_ledger (
            id, asset_id, movement_type, 
            from_outlet_id, to_outlet_id, 
            note, created_at
        )
        VALUES ($1, $2, 'replacement', (SELECT current_outlet_id FROM assets WHERE id = $2), NULL, 'Warranty Replacement', NOW())
        "#,
        movement_id,
        new_asset_id.0
    )
    .execute(&mut **tx)
    .await?;

    // 4. Update warranty notes
    if let Some(n) = notes {
        sqlx::query!(
            "UPDATE warranties SET notes = $1, updated_at = NOW() WHERE id = $2",
            n,
            warranty_id.0
        )
        .execute(&mut **tx)
        .await?;
    }

    Ok(movement_id)
}

pub async fn create_warranty(
    pool: &PgPool,
    id: WarrantyId,
    workflow_instance_id: WorkflowInstanceId,
    req: CreateWarrantyRequest,
) -> Result<Warranty, sqlx::Error> {
    // Use provided expiry or default to 1 year
    let warranty_expiry = req
        .warranty_expiry
        .unwrap_or_else(|| req.purchase_date + chrono::Duration::days(365));

    query_as!(
        Warranty,
        r#"
        INSERT INTO warranties (
            id, asset_id, outlet_id, workflow_instance_id,
            customer_name, customer_phone, purchase_date, warranty_expiry,
            complaint_id, notes
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING 
            id as "id: _",
            asset_id as "asset_id: _",
            complaint_id as "complaint_id: _",
            outlet_id as "outlet_id: _",
            workflow_instance_id as "workflow_instance_id: _",
            customer_name, customer_phone,
            purchase_date, warranty_expiry,
            test_report, notes,
            created_at, updated_at
        "#,
        id.0,
        req.asset_id.0,
        req.outlet_id.0,
        workflow_instance_id.0,
        req.customer_name,
        req.customer_phone,
        req.purchase_date,
        warranty_expiry,
        req.complaint_id.map(|cid| cid.0),
        req.notes
    )
    .fetch_one(pool)
    .await
}

pub async fn get_warranty(pool: &PgPool, id: WarrantyId) -> Result<Option<Warranty>, sqlx::Error> {
    query_as!(
        Warranty,
        r#"
        SELECT 
            id as "id: _",
            asset_id as "asset_id: _",
            complaint_id as "complaint_id: _",
            outlet_id as "outlet_id: _",
            workflow_instance_id as "workflow_instance_id: _",
            customer_name, customer_phone,
            purchase_date, warranty_expiry,
            test_report, notes,
            created_at, updated_at
        FROM warranties
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

pub async fn list_warranties(
    pool: &PgPool,
    limit: i64,
    offset: i64,
    outlet_id: Option<crate::business::metadata::OutletId>,
    asset_id: Option<crate::business::metadata::AssetId>,
    search: Option<String>,
) -> Result<(Vec<Warranty>, i64), sqlx::Error> {
    // 1. Get total count
    let mut qb_count = QueryBuilder::new("SELECT COUNT(*) FROM warranties WHERE 1=1");

    if let Some(oid) = outlet_id {
        qb_count.push(" AND outlet_id = ");
        qb_count.push_bind(oid.0);
    }

    if let Some(aid) = asset_id {
        qb_count.push(" AND asset_id = ");
        qb_count.push_bind(aid.0);
    }

    if let Some(s) = search.as_ref() {
        let pattern = format!("%{}%", s);
        qb_count.push(" AND (customer_name ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(" OR customer_phone ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(")");
    }

    let total: i64 = qb_count.build_query_scalar().fetch_one(pool).await?;

    // 2. Get paginated results
    let mut qb = QueryBuilder::new(
        r#"
        SELECT 
            id,
            asset_id,
            complaint_id,
            outlet_id,
            workflow_instance_id,
            customer_name, customer_phone,
            purchase_date, warranty_expiry,
            test_report, notes,
            created_at, updated_at
        FROM warranties
        WHERE 1=1
        "#,
    );

    if let Some(oid) = outlet_id {
        qb.push(" AND outlet_id = ");
        qb.push_bind(oid.0);
    }

    if let Some(aid) = asset_id {
        qb.push(" AND asset_id = ");
        qb.push_bind(aid.0);
    }

    if let Some(s) = search {
        let pattern = format!("%{}%", s);
        qb.push(" AND (customer_name ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR customer_phone ILIKE ");
        qb.push_bind(pattern.clone());
        qb.push(")");
    }

    qb.push(" ORDER BY created_at DESC LIMIT ");
    qb.push_bind(limit);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let warranties = qb.build_query_as::<Warranty>().fetch_all(pool).await?;

    Ok((warranties, total))
}
