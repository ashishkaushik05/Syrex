use crate::business::metadata::OrganizationId;
use crate::reporting::errors::ReportError;
use crate::reporting::models::*;
use sqlx::PgPool;

/// Get current inventory stock by outlet and product
/// Aggregates from assets to compute current stock
/// Optionally filters by organization
/// Get current inventory stock by outlet and product
/// Aggregates from assets to compute current stock
/// Optionally filters by organization
pub async fn get_inventory_stock(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<InventoryStockItem>, i64), ReportError> {
    let total = if let Some(org) = org_id {
        sqlx::query_scalar!(
            r#"
            SELECT COUNT(*)::bigint
            FROM (
                SELECT 1 FROM assets a
                INNER JOIN outlets o ON a.current_outlet_id = o.id
                WHERE a.current_outlet_id IS NOT NULL
                  AND a.status != 'sold'
                  AND o.org_id = $1
                GROUP BY a.current_outlet_id, a.product_id
            ) t
            "#,
            org.0
        )
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_scalar!(
            r#"
            SELECT COUNT(*)::bigint
            FROM (
                SELECT 1 FROM assets a
                WHERE a.current_outlet_id IS NOT NULL
                  AND a.status != 'sold'
                GROUP BY a.current_outlet_id, a.product_id
            ) t
            "#
        )
        .fetch_one(pool)
        .await?
    };

    let items = if let Some(org) = org_id {
        sqlx::query_as!(
            InventoryStockItem,
            r#"
            SELECT 
                a.current_outlet_id as "outlet_id!",
                a.product_id as "product_id!: _",
                COUNT(a.id)::bigint as "quantity!"
            FROM assets a
            INNER JOIN outlets o ON a.current_outlet_id = o.id
            WHERE a.current_outlet_id IS NOT NULL
              AND a.status != 'sold'
              AND o.org_id = $1
            GROUP BY a.current_outlet_id, a.product_id
            ORDER BY a.current_outlet_id, a.product_id
            LIMIT $2 OFFSET $3
            "#,
            org.0,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as!(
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
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?
    };

    Ok((items, total.unwrap_or(0)))
}

/// Get complaint summary by status
/// Optionally filters by organization
pub async fn get_complaint_summary(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<ComplaintSummary, ReportError> {
    if let Some(org) = org_id {
        let result = sqlx::query!(
            r#"
            SELECT 
                COUNT(*)::bigint as total,
                COUNT(*) FILTER (WHERE c.status = 'open')::bigint as open,
                COUNT(*) FILTER (WHERE c.status = 'assigned')::bigint as assigned,
                COUNT(*) FILTER (WHERE c.status = 'resolved')::bigint as resolved,
                COUNT(*) FILTER (WHERE c.status = 'closed')::bigint as closed
            FROM complaints c
            INNER JOIN outlets o ON c.outlet_id = o.id
            WHERE o.org_id = $1
            "#,
            org.0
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
    } else {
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
}

/// List complaints with optional filters and pagination
/// Optionally filters by organization
pub async fn list_complaints(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
    status: Option<String>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<ComplaintListItem>, i64), ReportError> {
    // Build count query
    let total = if let Some(org) = org_id {
        if let Some(ref status_filter) = status {
            sqlx::query_scalar!(
                r#"
                SELECT COUNT(*)::bigint
                FROM complaints c
                INNER JOIN outlets o ON c.outlet_id = o.id
                WHERE o.org_id = $1 AND c.status = $2
                "#,
                org.0,
                status_filter
            )
            .fetch_one(pool)
            .await?
        } else {
            sqlx::query_scalar!(
                r#"
                SELECT COUNT(*)::bigint
                FROM complaints c
                INNER JOIN outlets o ON c.outlet_id = o.id
                WHERE o.org_id = $1
                "#,
                org.0
            )
            .fetch_one(pool)
            .await?
        }
    } else {
        if let Some(ref status_filter) = status {
            sqlx::query_scalar!(
                "SELECT COUNT(*)::bigint FROM complaints WHERE status = $1",
                status_filter
            )
            .fetch_one(pool)
            .await?
        } else {
            sqlx::query_scalar!("SELECT COUNT(*)::bigint FROM complaints")
                .fetch_one(pool)
                .await?
        }
    };

    // Build list query
    let items = if let Some(org) = org_id {
        if let Some(status_filter) = status {
            sqlx::query_as!(
                ComplaintListItem,
                r#"
                SELECT 
                    c.id as "id!",
                    c.status as "status!",
                    c.created_at as "created_at!",
                    c.outlet_id as "outlet_id: _",
                    c.asset_id as "asset_id: _"
                FROM complaints c
                INNER JOIN outlets o ON c.outlet_id = o.id
                WHERE o.org_id = $1 AND c.status = $2
                ORDER BY c.created_at DESC
                LIMIT $3 OFFSET $4
                "#,
                org.0,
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
                    c.id as "id!",
                    c.status as "status!",
                    c.created_at as "created_at!",
                    c.outlet_id as "outlet_id: _",
                    c.asset_id as "asset_id: _"
                FROM complaints c
                INNER JOIN outlets o ON c.outlet_id = o.id
                WHERE o.org_id = $1
                ORDER BY c.created_at DESC
                LIMIT $2 OFFSET $3
                "#,
                org.0,
                limit,
                offset
            )
            .fetch_all(pool)
            .await?
        }
    } else {
        if let Some(status_filter) = status {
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
        }
    };

    Ok((items, total.unwrap_or(0)))
}

/// Get warranty summary with metrics
/// Optionally filters by organization
pub async fn get_warranty_summary(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<WarrantySummary, ReportError> {
    if let Some(org) = org_id {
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
            JOIN outlets o ON w.outlet_id = o.id
            WHERE o.org_id = $1
            "#,
            org.0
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
    } else {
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
}

/// Get asset failure rate by product
/// Calculates failures based on complaints/warranties per product
/// Optionally filters by organization
pub async fn get_asset_failure_rate(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<AssetFailureRate>, ReportError> {
    if let Some(org) = org_id {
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
            LEFT JOIN outlets o ON a.current_outlet_id = o.id
            LEFT JOIN complaints c ON c.asset_id = a.id
            WHERE o.org_id = $1
            GROUP BY a.product_id
            HAVING COUNT(DISTINCT a.id) > 0
            ORDER BY failure_rate DESC
            "#,
            org.0
        )
        .fetch_all(pool)
        .await?;

        Ok(items
            .into_iter()
            .map(|row| AssetFailureRate {
                product_id: row.product_id,
                failures: row.failures.unwrap_or(0),
                total_assets: row.total_assets.unwrap_or(0),
                failure_rate: row.failure_rate.unwrap_or(0.0),
            })
            .collect())
    } else {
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

        Ok(items
            .into_iter()
            .map(|row| AssetFailureRate {
                product_id: row.product_id,
                failures: row.failures.unwrap_or(0),
                total_assets: row.total_assets.unwrap_or(0),
                failure_rate: row.failure_rate.unwrap_or(0.0),
            })
            .collect())
    }
}

/// Get consolidated dashboard statistics
/// Optionally filters by organization
pub async fn get_dashboard_stats(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<DashboardStats, ReportError> {
    if let Some(org) = org_id {
        let stats = sqlx::query!(
            r#"
            SELECT
                (SELECT COUNT(*)::bigint FROM assets a INNER JOIN outlets o ON a.current_outlet_id = o.id WHERE o.org_id = $1) as total_assets,
                (SELECT COUNT(*)::bigint FROM outlets WHERE org_id = $1) as total_outlets,
                (SELECT COUNT(*)::bigint FROM complaints c INNER JOIN outlets o ON c.outlet_id = o.id WHERE o.org_id = $1 AND c.status = 'open') as open_complaints,
                (SELECT COUNT(*)::bigint FROM warranties w INNER JOIN outlets o ON w.outlet_id = o.id WHERE o.org_id = $1) as pending_warranties
            "#,
            org.0
        )
        .fetch_one(pool)
        .await?;

        Ok(DashboardStats {
            total_assets: stats.total_assets.unwrap_or(0),
            total_outlets: stats.total_outlets.unwrap_or(0),
            open_complaints: stats.open_complaints.unwrap_or(0),
            pending_warranties: stats.pending_warranties.unwrap_or(0),
            low_stock_items: 0,
        })
    } else {
        let stats = sqlx::query!(
            r#"
            SELECT
                (SELECT COUNT(*)::bigint FROM assets) as total_assets,
                (SELECT COUNT(*)::bigint FROM outlets) as total_outlets,
                (SELECT COUNT(*)::bigint FROM complaints WHERE status = 'open') as open_complaints,
                (SELECT COUNT(*)::bigint FROM warranties) as pending_warranties
            "#
        )
        .fetch_one(pool)
        .await?;

        Ok(DashboardStats {
            total_assets: stats.total_assets.unwrap_or(0),
            total_outlets: stats.total_outlets.unwrap_or(0),
            open_complaints: stats.open_complaints.unwrap_or(0),
            pending_warranties: stats.pending_warranties.unwrap_or(0),
            low_stock_items: 0,
        })
    }
}

pub async fn get_complaint_trend(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<TrendData>, ReportError> {
    let result = if let Some(org) = org_id {
        sqlx::query_as!(
            TrendData,
            r#"
            SELECT 
                TO_CHAR(c.created_at, 'YYYY-MM') as "period!",
                COUNT(*)::bigint as "count!"
            FROM complaints c
            JOIN outlets o ON c.outlet_id = o.id
            WHERE o.org_id = $1
            GROUP BY 1
            ORDER BY 1 DESC
            LIMIT 12
            "#,
            org.0
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as!(
            TrendData,
            r#"
            SELECT 
                TO_CHAR(created_at, 'YYYY-MM') as "period!",
                COUNT(*)::bigint as "count!"
            FROM complaints
            GROUP BY 1
            ORDER BY 1 DESC
            LIMIT 12
            "#
        )
        .fetch_all(pool)
        .await?
    };
    Ok(result)
}

pub async fn get_sales_trend(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<TrendData>, ReportError> {
    // Sales are defined as OUTWARD movements in ledger
    let result = if let Some(org) = org_id {
        sqlx::query_as!(
            TrendData,
            r#"
            SELECT 
                TO_CHAR(l.created_at, 'YYYY-MM') as "period!",
                COUNT(*)::bigint as "count!"
            FROM inventory_ledger l
            JOIN outlets o ON l.from_outlet_id = o.id
            -- We assume outward from our outlet is a sale/dispatch
            WHERE l.movement_type = 'outward'
              AND o.org_id = $1
            GROUP BY 1
            ORDER BY 1 DESC
            LIMIT 12
            "#,
            org.0
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as!(
            TrendData,
            r#"
            SELECT 
                TO_CHAR(created_at, 'YYYY-MM') as "period!",
                COUNT(*)::bigint as "count!"
            FROM inventory_ledger
            WHERE movement_type = 'outward'
            GROUP BY 1
            ORDER BY 1 DESC
            LIMIT 12
            "#
        )
        .fetch_all(pool)
        .await?
    };
    Ok(result)
}

pub async fn get_top_products(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
    limit: i64,
) -> Result<Vec<TopEntity>, ReportError> {
    let limit = limit.clamp(1, 100);
    // Top products by sales (outward movement)
    let result = if let Some(org) = org_id {
        sqlx::query_as!(
            TopEntity,
            r#"
            SELECT 
                p.id as "id!",
                p.name as "name!",
                COUNT(l.id)::bigint as "count!"
            FROM products p
            JOIN assets a ON a.product_id = p.id
            JOIN inventory_ledger l ON l.asset_id = a.id
            JOIN outlets o ON l.from_outlet_id = o.id
            WHERE l.movement_type = 'outward'
              AND o.org_id = $1
            GROUP BY p.id, p.name
            ORDER BY "count!" DESC
            LIMIT $2
            "#,
            org.0,
            limit
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as!(
            TopEntity,
            r#"
            SELECT 
                p.id as "id!",
                p.name as "name!",
                COUNT(l.id)::bigint as "count!"
            FROM products p
            JOIN assets a ON a.product_id = p.id
            JOIN inventory_ledger l ON l.asset_id = a.id
            WHERE l.movement_type = 'outward'
            GROUP BY p.id, p.name
            ORDER BY "count!" DESC
            LIMIT $1
            "#,
            limit
        )
        .fetch_all(pool)
        .await?
    };
    Ok(result)
}

pub async fn export_assets(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<AssetExportRow>, ReportError> {
    let result = if let Some(org) = org_id {
        sqlx::query_as!(
            AssetExportRow,
            r#"
            SELECT 
                a.id as "id!",
                a.serial_number as "serial_number!",
                p.name as "product_name!",
                a.status::text as "status!",
                o.name as "outlet_name",
                a.condition::text as "condition!",
                a.manufactured_at as "manufactured_at!",
                a.created_at as "created_at!"
            FROM assets a
            JOIN products p ON a.product_id = p.id
            LEFT JOIN outlets o ON a.current_outlet_id = o.id
            WHERE o.org_id = $1
            ORDER BY a.created_at DESC
            "#,
            org.0
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as!(
            AssetExportRow,
            r#"
            SELECT 
                a.id as "id!",
                a.serial_number as "serial_number!",
                p.name as "product_name!",
                a.status::text as "status!",
                o.name as "outlet_name",
                a.condition::text as "condition!",
                a.manufactured_at as "manufactured_at!",
                a.created_at as "created_at!"
            FROM assets a
            JOIN products p ON a.product_id = p.id
            LEFT JOIN outlets o ON a.current_outlet_id = o.id
            ORDER BY a.created_at DESC
            "#
        )
        .fetch_all(pool)
        .await?
    };
    Ok(result)
}
