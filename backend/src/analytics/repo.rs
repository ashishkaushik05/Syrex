use crate::analytics::models::*;
use crate::business::metadata::OrganizationId;
use sqlx::PgPool;

pub async fn get_warranty_trends(
    pool: &PgPool,
    start_date: chrono::NaiveDate,
    end_date: chrono::NaiveDate,
    org_id: Option<OrganizationId>,
) -> Result<Vec<WarrantyTrendMetric>, sqlx::Error> {
    if let Some(org) = org_id {
        sqlx::query_as!(
            WarrantyTrendMetric,
            r#"
            SELECT
                date(w.created_at) as "date!",
                count(*) as "count!"
            FROM warranties w
            JOIN outlets o ON w.outlet_id = o.id
            WHERE w.created_at >= $1 AND w.created_at <= $2
              AND o.org_id = $3
            GROUP BY date(w.created_at)
            ORDER BY date(w.created_at) ASC
            "#,
            start_date
                .and_hms_opt(0, 0, 0)
                .map(|d| d.and_utc())
                .unwrap(),
            end_date
                .and_hms_opt(23, 59, 59)
                .map(|d| d.and_utc())
                .unwrap(),
            org.0
        )
        .fetch_all(pool)
        .await
    } else {
        sqlx::query_as!(
            WarrantyTrendMetric,
            r#"
            SELECT
                date(created_at) as "date!",
                count(*) as "count!"
            FROM warranties
            WHERE created_at >= $1 AND created_at <= $2
            GROUP BY date(created_at)
            ORDER BY date(created_at) ASC
            "#,
            start_date
                .and_hms_opt(0, 0, 0)
                .map(|d| d.and_utc())
                .unwrap(),
            end_date
                .and_hms_opt(23, 59, 59)
                .map(|d| d.and_utc())
                .unwrap()
        )
        .fetch_all(pool)
        .await
    }
}

pub async fn get_top_outlets(
    pool: &PgPool,
    limit: i64,
    start_date: chrono::NaiveDate,
    end_date: chrono::NaiveDate,
    org_id: Option<OrganizationId>,
) -> Result<Vec<TopOutletMetric>, sqlx::Error> {
    if let Some(org) = org_id {
        sqlx::query_as!(
            TopOutletMetric,
            r#"
            SELECT
                o.id as "outlet_id: crate::business::metadata::OutletId",
                o.name as "outlet_name!",
                count(w.id) as "warranty_count!"
            FROM warranties w
            JOIN outlets o ON w.outlet_id = o.id
            WHERE w.created_at >= $1 AND w.created_at <= $2
              AND o.org_id = $3
            GROUP BY o.id, o.name
            ORDER BY "warranty_count!" DESC
            LIMIT $4
            "#,
            start_date
                .and_hms_opt(0, 0, 0)
                .map(|d| d.and_utc())
                .unwrap(),
            end_date
                .and_hms_opt(23, 59, 59)
                .map(|d| d.and_utc())
                .unwrap(),
            org.0,
            limit
        )
        .fetch_all(pool)
        .await
    } else {
        sqlx::query_as!(
            TopOutletMetric,
            r#"
            SELECT
                o.id as "outlet_id: crate::business::metadata::OutletId",
                o.name as "outlet_name!",
                count(w.id) as "warranty_count!"
            FROM warranties w
            JOIN outlets o ON w.outlet_id = o.id
            WHERE w.created_at >= $1 AND w.created_at <= $2
            GROUP BY o.id, o.name
            ORDER BY "warranty_count!" DESC
            LIMIT $3
            "#,
            start_date
                .and_hms_opt(0, 0, 0)
                .map(|d| d.and_utc())
                .unwrap(),
            end_date
                .and_hms_opt(23, 59, 59)
                .map(|d| d.and_utc())
                .unwrap(),
            limit
        )
        .fetch_all(pool)
        .await
    }
}

pub async fn get_complaint_trends(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<PeriodTrendMetric>, sqlx::Error> {
    // Note: Complaint trends are typically monthly, not limited by date range in the original implementation
    // But aligning to date range would be better. For now keeping simplistic monthly trend.
    if let Some(org) = org_id {
        sqlx::query_as!(
            PeriodTrendMetric,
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
        .await
    } else {
        sqlx::query_as!(
            PeriodTrendMetric,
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
        .await
    }
}

pub async fn get_sales_trends(
    pool: &PgPool,
    org_id: Option<OrganizationId>,
) -> Result<Vec<PeriodTrendMetric>, sqlx::Error> {
    // Sales are defined as OUTWARD movements in ledger
    // Assuming DateRangeQuery is used. The original reporting query used 'limit 12' monthly.
    // We should allow date range filtering if possible, or stick to 12 months.
    // Let's stick to 12 months for consistency with previous implementation, ignoring query dates for now or using them?
    // The previous implementation ignored inputs other than org_id.
    // But generic analytics usually allows date range.
    // If I use DateRangeQuery, I should filter by `created_at`.

    // For now, reproducing original behavior (Last 12 months)

    if let Some(org) = org_id {
        sqlx::query_as!(
            PeriodTrendMetric,
            r#"
            SELECT 
                TO_CHAR(l.created_at, 'YYYY-MM') as "period!",
                COUNT(*)::bigint as "count!"
            FROM inventory_ledger l
            JOIN outlets o ON l.from_outlet_id = o.id
            WHERE l.movement_type = 'outward'
              AND o.org_id = $1
            GROUP BY 1
            ORDER BY 1 DESC
            LIMIT 12
            "#,
            org.0
        )
        .fetch_all(pool)
        .await
    } else {
        sqlx::query_as!(
            PeriodTrendMetric,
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
        .await
    }
}

pub async fn get_top_products(
    pool: &PgPool,
    limit: i64,
    org_id: Option<OrganizationId>,
) -> Result<Vec<TopProductMetric>, sqlx::Error> {
    // Top products by sales (outward movement from ledger) OR simplified as warranties?
    // Reporting module used 'inventory_ledger' outward.
    // Let's use 'warranties' count as a proxy for "registrations/sales" if ledger is complex or empty.
    // Original used ledger. I'll stick to ledger if possible, but I don't see 'inventory_ledger' in the migration files I viewed?
    // I only viewed complaints, warranty, audit migrations.
    // Assuming 'inventory_ledger' exists from previous phases.
    // If not, I should check.
    // Wait, the original `reporting/repo.rs` compiled fine with `inventory_ledger`. So it must exist.

    let limit = limit.clamp(1, 100);

    if let Some(org) = org_id {
        sqlx::query_as!(
            TopProductMetric,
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
        .await
    } else {
        sqlx::query_as!(
            TopProductMetric,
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
        .await
    }
}
