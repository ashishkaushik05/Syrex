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
) -> Result<Vec<Complaint>, sqlx::Error> {
    let limit = limit.unwrap_or(100).min(1000);
    let offset = offset.unwrap_or(0);

    // Build query dynamically based on filters
    if let Some(asset_id) = asset_id {
        if let Some(status) = status {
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
                WHERE asset_id = $1 AND status = $2
                ORDER BY created_at DESC
                LIMIT $3 OFFSET $4
                "#,
                asset_id.0,
                status.to_string(),
                limit,
                offset
            )
            .fetch_all(pool)
            .await
        } else {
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
                WHERE asset_id = $1
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#,
                asset_id.0,
                limit,
                offset
            )
            .fetch_all(pool)
            .await
        }
    } else if let Some(outlet_id) = outlet_id {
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
            WHERE outlet_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            outlet_id.0,
            limit,
            offset
        )
        .fetch_all(pool)
        .await
    } else if let Some(status) = status {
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
            WHERE status = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            status.to_string(),
            limit,
            offset
        )
        .fetch_all(pool)
        .await
    } else {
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
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(pool)
        .await
    }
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
