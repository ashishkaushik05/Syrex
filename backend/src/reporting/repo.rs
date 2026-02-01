use crate::reporting::errors::ReportError;
use crate::reporting::models::*;
use sqlx::PgPool;

/// Get current inventory stock by outlet and product
/// Aggregates from inventory_ledger to compute current stock
pub async fn get_inventory_stock(pool: &PgPool) -> Result<Vec<InventoryStockItem>, ReportError> {
    let items = sqlx::query_as!(
        InventoryStockItem,
        r#"
        SELECT 
            a.current_outlet_id as "outlet_id!",
            a.product_id as "product_id!: _",
            COUNT(a.id)::bigint as "quantity!"
        FROM assets a
        WHERE a.current_outlet_id IS NOT NULL
          AND a.status != 'sold'
        GROUP BY a.current_outlet_id, a.product_id
        ORDER BY a.current_outlet_id, a.product_id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(items)
}

/// Get complaint summary by status
pub async fn get_complaint_summary(pool: &PgPool) -> Result<ComplaintSummary, ReportError> {
    let result = sqlx::query!(
        r#"
        SELECT 
            COUNT(*)::bigint as total,
            COUNT(*) FILTER (WHERE status = 'open')::bigint as open,
            COUNT(*) FILTER (WHERE status = 'assigned')::bigint as assigned,
            COUNT(*) FILTER (WHERE status = 'resolved')::bigint as resolved,
            COUNT(*) FILTER (WHERE status = 'closed')::bigint as closed
        FROM complaints
        "#
    )
    .fetch_one(pool)
    .await?;

    Ok(ComplaintSummary {
        total: result.total.unwrap_or(0),
        open: result.open.unwrap_or(0),
        assigned: result.assigned.unwrap_or(0),
        resolved: result.resolved.unwrap_or(0),
        closed: result.closed.unwrap_or(0),
    })
}

/// List complaints with optional filters and pagination
pub async fn list_complaints(
    pool: &PgPool,
    status: Option<String>,
    limit: i64,
    offset: i64,
) -> Result<Vec<ComplaintListItem>, ReportError> {
    let items = if let Some(status_filter) = status {
        sqlx::query_as!(
            ComplaintListItem,
            r#"
            SELECT 
                id as "id!",
                status as "status!",
                created_at as "created_at!",
                outlet_id as "outlet_id: _",
                asset_id as "asset_id: _"
            FROM complaints
            WHERE status = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            status_filter,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as!(
            ComplaintListItem,
            r#"
            SELECT 
                id as "id!",
                status as "status!",
                created_at as "created_at!",
                outlet_id as "outlet_id: _",
                asset_id as "asset_id: _"
            FROM complaints
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?
    };

    Ok(items)
}

/// Get warranty summary with metrics
pub async fn get_warranty_summary(pool: &PgPool) -> Result<WarrantySummary, ReportError> {
    let result = sqlx::query!(
        r#"
        SELECT 
            COUNT(*)::bigint as total,
            COUNT(*) FILTER (WHERE ws.key = 'approved')::bigint as approved,
            COUNT(*) FILTER (WHERE ws.key = 'rejected')::bigint as rejected,
            COUNT(*) FILTER (WHERE ws.key NOT IN ('approved', 'rejected', 'completed'))::bigint as in_progress,
            (AVG(
                EXTRACT(EPOCH FROM (w.updated_at - w.created_at)) / 3600
            ) FILTER (WHERE ws.key IN ('approved', 'rejected', 'completed')))::DOUBLE PRECISION as avg_resolution_hours
        FROM warranties w
        JOIN workflow_instances wi ON w.workflow_instance_id = wi.id
        JOIN workflow_states ws ON wi.current_state_id = ws.id
        "#
    )
    .fetch_one(pool)
    .await?;

    Ok(WarrantySummary {
        total: result.total.unwrap_or(0),
        approved: result.approved.unwrap_or(0),
        rejected: result.rejected.unwrap_or(0),
        in_progress: result.in_progress.unwrap_or(0),
        avg_resolution_time_hours: result.avg_resolution_hours,
    })
}

/// Get asset failure rate by product
/// Calculates failures based on complaints/warranties per product
pub async fn get_asset_failure_rate(pool: &PgPool) -> Result<Vec<AssetFailureRate>, ReportError> {
    let items = sqlx::query!(
        r#"
        SELECT 
            a.product_id as "product_id!",
            COUNT(DISTINCT c.id)::bigint as failures,
            COUNT(DISTINCT a.id)::bigint as total_assets,
            CASE 
                WHEN COUNT(DISTINCT a.id) > 0 
                THEN (COUNT(DISTINCT c.id)::float / COUNT(DISTINCT a.id)::float)
                ELSE 0.0
            END as failure_rate
        FROM products p
        LEFT JOIN assets a ON a.product_id = p.id
        LEFT JOIN complaints c ON c.asset_id = a.id
        GROUP BY a.product_id
        HAVING COUNT(DISTINCT a.id) > 0
        ORDER BY failure_rate DESC
        "#
    )
    .fetch_all(pool)
    .await?;

    let result = items
        .into_iter()
        .map(|row| AssetFailureRate {
            product_id: row.product_id,
            failures: row.failures.unwrap_or(0),
            total_assets: row.total_assets.unwrap_or(0),
            failure_rate: row.failure_rate.unwrap_or(0.0),
        })
        .collect();

    Ok(result)
}
