use super::models::{AssignEngineerRequest, Complaint, CreateComplaintRequest};
use crate::business::metadata::{
    AssetId, ComplaintId, ComplaintRequestType, ComplaintStatus, OutletId,
};
use sqlx::PgPool;
use uuid::Uuid;

/// Purpose: Create a new complaint
/// Inputs: pool, id, request
/// Output: Created complaint
/// Errors: Database errors
pub async fn create_complaint(
    pool: &PgPool,
    id: ComplaintId,
    req: CreateComplaintRequest,
) -> Result<Complaint, sqlx::Error> {
    sqlx::query_as!(
        Complaint,
        r#"
        INSERT INTO complaints (
            id, asset_id, outlet_id,
            customer_name, customer_phone, alternate_phone,
            address, city, state, pincode,
            description, request_type,
            assigned_asi, assigned_engineer,
            status
        )
        VALUES (
            $1, $2, $3,
            $4, $5, $6,
            $7, $8, $9, $10,
            $11, $12,
            $13, $14,
            $15
        )
        RETURNING
            id as "id: ComplaintId",
            asset_id as "asset_id: AssetId",
            outlet_id as "outlet_id: OutletId",
            customer_name,
            customer_phone,
            alternate_phone,
            address,
            city,
            state,
            pincode,
            description,
            request_type as "request_type: ComplaintRequestType",
            assigned_asi,
            assigned_engineer,
            status as "status: ComplaintStatus",
            created_at as "created_at!",
            updated_at as "updated_at!"
        "#,
        id.0,
        req.asset_id.0,
        req.outlet_id.map(|o| o.0),
        req.customer_name,
        req.customer_phone,
        req.alternate_phone,
        req.address,
        req.city,
        req.state,
        req.pincode,
        req.description,
        req.request_type.to_string(),
        None::<Uuid>, // assigned_asi
        None::<Uuid>, // assigned_engineer
        ComplaintStatus::Open.to_string()
    )
    .fetch_one(pool)
    .await
}

/// Purpose: Get complaint by ID
/// Inputs: pool, id
/// Output: Optional complaint
/// Errors: Database errors
pub async fn get_complaint(
    pool: &PgPool,
    id: ComplaintId,
) -> Result<Option<Complaint>, sqlx::Error> {
    sqlx::query_as!(
        Complaint,
        r#"
        SELECT
            id as "id: ComplaintId",
            asset_id as "asset_id: AssetId",
            outlet_id as "outlet_id: OutletId",
            customer_name,
            customer_phone,
            alternate_phone,
            address,
            city,
            state,
            pincode,
            description,
            request_type as "request_type: ComplaintRequestType",
            assigned_asi,
            assigned_engineer,
            status as "status: ComplaintStatus",
            created_at as "created_at!",
            updated_at as "updated_at!"
        FROM complaints
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

/// Purpose: List complaints with optional filters
/// Inputs: pool, asset_id, outlet_id, status, limit, offset
/// Output: List of complaints
/// Errors: Database errors
pub async fn list_complaints(
    pool: &PgPool,
    asset_id: Option<AssetId>,
    outlet_id: Option<OutletId>,
    status: Option<ComplaintStatus>,
    limit: Option<i64>,
    offset: Option<i64>,
    search: Option<String>,
) -> Result<(Vec<Complaint>, i64), sqlx::Error> {
    let limit = limit.unwrap_or(100).clamp(1, 1000);
    let offset = offset.unwrap_or(0).max(0); // Ensure non-negative offset

    tracing::info!(
        "list_complaints: Building query with filters - asset_id={:?}, outlet_id={:?}, status={:?}, limit={}, offset={}, search={:?}",
        asset_id,
        outlet_id,
        status,
        limit,
        offset,
        search
    );

    use sqlx::QueryBuilder;

    let mut qb_count = QueryBuilder::new("SELECT COUNT(*) FROM complaints WHERE 1=1");
    let mut qb_list = QueryBuilder::new(
        r#"
        SELECT
            id, asset_id, outlet_id, customer_name, customer_phone, alternate_phone,
            address, city, state, pincode, description, request_type,
            assigned_asi, assigned_engineer, status, created_at, updated_at
        FROM complaints
        WHERE 1=1
        "#,
    );

    if let Some(aid) = asset_id {
        qb_count.push(" AND asset_id = ");
        qb_count.push_bind(aid.0);
        qb_list.push(" AND asset_id = ");
        qb_list.push_bind(aid.0);
    }

    if let Some(oid) = outlet_id {
        qb_count.push(" AND outlet_id = ");
        qb_count.push_bind(oid.0);
        qb_list.push(" AND outlet_id = ");
        qb_list.push_bind(oid.0);
    }

    if let Some(sts) = status {
        qb_count.push(" AND status = ");
        qb_count.push_bind(sts.to_string());
        qb_list.push(" AND status = ");
        qb_list.push_bind(sts.to_string());
    }

    if let Some(s) = search {
        let pattern = format!("%{}%", s);
        qb_count.push(" AND (customer_name ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(" OR customer_phone ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(" OR description ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(")");

        qb_list.push(" AND (customer_name ILIKE ");
        qb_list.push_bind(pattern.clone());
        qb_list.push(" OR customer_phone ILIKE ");
        qb_list.push_bind(pattern.clone());
        qb_list.push(" OR description ILIKE ");
        qb_list.push_bind(pattern.clone());
        qb_list.push(")");
    }

    tracing::info!("list_complaints: Executing count query");
    let total: i64 = qb_count
        .build_query_scalar()
        .fetch_one(pool)
        .await
        .map_err(|e| {
            tracing::error!("list_complaints: Count query failed: {:?}", e);
            e
        })?;

    tracing::info!("list_complaints: Total count = {}", total);

    qb_list.push(" ORDER BY created_at DESC LIMIT ");
    qb_list.push_bind(limit);
    qb_list.push(" OFFSET ");
    qb_list.push_bind(offset);

    tracing::info!("list_complaints: Executing data query");
    let complaints = qb_list
        .build_query_as::<Complaint>()
        .fetch_all(pool)
        .await
        .map_err(|e| {
            tracing::error!("list_complaints: Data query failed: {:?}", e);
            e
        })?;

    tracing::info!(
        "list_complaints: Successfully fetched {} complaints",
        complaints.len()
    );

    Ok((complaints, total))
}

/// Purpose: Assign engineer to complaint
/// Inputs: pool, id, request
/// Output: Updated complaint
/// Errors: Database errors
pub async fn assign_engineer(
    pool: &PgPool,
    id: ComplaintId,
    req: AssignEngineerRequest,
    new_status: ComplaintStatus,
) -> Result<Complaint, sqlx::Error> {
    sqlx::query_as!(
        Complaint,
        r#"
        UPDATE complaints
        SET
            assigned_asi = $2,
            assigned_engineer = $3,
            status = $4
        WHERE id = $1
        RETURNING
            id as "id: ComplaintId",
            asset_id as "asset_id: AssetId",
            outlet_id as "outlet_id: OutletId",
            customer_name,
            customer_phone,
            alternate_phone,
            address,
            city,
            state,
            pincode,
            description,
            request_type as "request_type: ComplaintRequestType",
            assigned_asi,
            assigned_engineer,
            status as "status: ComplaintStatus",
            created_at as "created_at!",
            updated_at as "updated_at!"
        "#,
        id.0,
        req.assigned_asi,
        req.assigned_engineer,
        new_status.to_string()
    )
    .fetch_one(pool)
    .await
}

/// Purpose: Update complaint status
/// Inputs: pool, id, new_status
/// Output: Updated complaint
/// Errors: Database errors
pub async fn update_status(
    pool: &PgPool,
    id: ComplaintId,
    new_status: ComplaintStatus,
) -> Result<Complaint, sqlx::Error> {
    sqlx::query_as!(
        Complaint,
        r#"
        UPDATE complaints
        SET status = $2
        WHERE id = $1
        RETURNING
            id as "id: ComplaintId",
            asset_id as "asset_id: AssetId",
            outlet_id as "outlet_id: OutletId",
            customer_name,
            customer_phone,
            alternate_phone,
            address,
            city,
            state,
            pincode,
            description,
            request_type as "request_type: ComplaintRequestType",
            assigned_asi,
            assigned_engineer,
            status as "status: ComplaintStatus",
            created_at as "created_at!",
            updated_at as "updated_at!"
        "#,
        id.0,
        new_status.to_string()
    )
    .fetch_one(pool)
    .await
}

/// Purpose: Update details of a complaint
/// Inputs: pool, id, request
/// Output: Updated complaint
/// Errors: Database errors
pub async fn update_complaint(
    pool: &PgPool,
    id: ComplaintId,
    req: super::models::UpdateComplaintRequest,
) -> Result<Complaint, sqlx::Error> {
    sqlx::query_as!(
        Complaint,
        r#"
        UPDATE complaints
        SET
            customer_name = COALESCE($2, customer_name),
            customer_phone = COALESCE($3, customer_phone),
            alternate_phone = COALESCE($4, alternate_phone),
            address = COALESCE($5, address),
            city = COALESCE($6, city),
            state = COALESCE($7, state),
            pincode = COALESCE($8, pincode),
            description = COALESCE($9, description),
            request_type = COALESCE($10, request_type),
            updated_at = NOW()
        WHERE id = $1
        RETURNING
            id as "id: ComplaintId",
            asset_id as "asset_id: AssetId",
            outlet_id as "outlet_id: OutletId",
            customer_name,
            customer_phone,
            alternate_phone,
            address,
            city,
            state,
            pincode,
            description,
            request_type as "request_type: ComplaintRequestType",
            assigned_asi,
            assigned_engineer,
            status as "status: ComplaintStatus",
            created_at as "created_at!",
            updated_at as "updated_at!"
        "#,
        id.0,
        req.customer_name,
        req.customer_phone,
        req.alternate_phone,
        req.address,
        req.city,
        req.state,
        req.pincode,
        req.description,
        req.request_type.map(|t| t.to_string())
    )
    .fetch_one(pool)
    .await
}
