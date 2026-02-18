use super::models::{CreateOutletRequest, Outlet, UpdateOutletRequest};
use crate::business::metadata::{OutletId, OutletType};
use sqlx::PgPool;

pub async fn create_outlet(
    pool: &PgPool,
    id: OutletId,
    req: CreateOutletRequest,
) -> Result<Outlet, sqlx::Error> {
    sqlx::query_as!(
        Outlet,
        r#"
        INSERT INTO outlets (
            id, name, outlet_type, phone, email,
            address, city, state, pincode,
            pan_number, gst_number, aadhar_number,
            brand_name,
            sales_person_name, sales_person_number,
            account_holder_name, bank_name, bank_branch_name,
            bank_account_number, ifsc_code, account_type,
            parent_id, org_id
        )
        VALUES (
            $1, $2, $3, $4, $5,
            $6, $7, $8, $9,
            $10, $11, $12,
            $13,
            $14, $15,
            $16, $17, $18,
            $19, $20, $21,
            $22, $23
        )
        RETURNING
            id as "id: OutletId",
            name,
            outlet_type as "outlet_type: OutletType",
            phone,
            email,
            address,
            city,
            state,
            pincode,
            pan_number,
            gst_number,
            aadhar_number,
            brand_name,
            sales_person_name,
            sales_person_number,
            account_holder_name,
            bank_name,
            bank_branch_name,
            bank_account_number,
            ifsc_code,
            account_type,
            parent_id as "parent_id: OutletId",
            org_id as "org_id: crate::business::metadata::OrganizationId",
            created_at as "created_at!",
            updated_at as "updated_at!",
            deleted_at
        "#,
        id.0,
        req.name,
        req.outlet_type.to_string(),
        req.phone,
        req.email,
        req.address,
        req.city,
        req.state,
        req.pincode,
        req.pan_number,
        req.gst_number,
        req.aadhar_number,
        req.brand_name,
        req.sales_person_name,
        req.sales_person_number,
        req.account_holder_name,
        req.bank_name,
        req.bank_branch_name,
        req.bank_account_number,
        req.ifsc_code,
        req.account_type,
        req.parent_id.map(|id| id.0),
        req.org_id.map(|id| id.0)
    )
    .fetch_one(pool)
    .await
}

pub async fn get_outlet(pool: &PgPool, id: OutletId) -> Result<Option<Outlet>, sqlx::Error> {
    sqlx::query_as!(
        Outlet,
        r#"
        SELECT
            id as "id: OutletId",
            name,
            outlet_type as "outlet_type: OutletType",
            phone,
            email,
            address,
            city,
            state,
            pincode,
            pan_number,
            gst_number,
            aadhar_number,
            brand_name,
            sales_person_name,
            sales_person_number,
            account_holder_name,
            bank_name,
            bank_branch_name,
            bank_account_number,
            ifsc_code,
            account_type,
            parent_id as "parent_id: OutletId",
            org_id as "org_id: crate::business::metadata::OrganizationId",
            created_at as "created_at!",
            updated_at as "updated_at!",
            deleted_at
        FROM outlets
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

pub async fn list_outlets(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
    include_deleted: bool,
    search: Option<String>,
) -> Result<(Vec<Outlet>, i64), sqlx::Error> {
    let limit = limit.unwrap_or(20).min(100);
    let offset = offset.unwrap_or(0);

    let mut qb_count = sqlx::QueryBuilder::new("SELECT COUNT(*) FROM outlets WHERE 1=1");
    let mut qb_list = sqlx::QueryBuilder::new(
        r#"
        SELECT
            id, name, outlet_type, phone, email, address, city, state, pincode,
            pan_number, gst_number, aadhar_number, brand_name,
            sales_person_name, sales_person_number, account_holder_name,
            bank_name, bank_branch_name, bank_account_number, ifsc_code,
            account_type, parent_id, org_id, created_at, updated_at, deleted_at
        FROM outlets
        WHERE 1=1
        "#,
    );

    if !include_deleted {
        qb_count.push(" AND deleted_at IS NULL");
        qb_list.push(" AND deleted_at IS NULL");
    }

    if let Some(s) = search {
        let pattern = format!("%{}%", s);
        qb_count.push(" AND (name ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(" OR city ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(" OR state ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(" OR phone ILIKE ");
        qb_count.push_bind(pattern.clone());
        qb_count.push(")");

        qb_list.push(" AND (name ILIKE ");
        qb_list.push_bind(pattern.clone());
        qb_list.push(" OR city ILIKE ");
        qb_list.push_bind(pattern.clone());
        qb_list.push(" OR state ILIKE ");
        qb_list.push_bind(pattern.clone());
        qb_list.push(" OR phone ILIKE ");
        qb_list.push_bind(pattern.clone());
        qb_list.push(")");
    }

    let total: i64 = qb_count.build_query_scalar().fetch_one(pool).await?;

    qb_list.push(" ORDER BY created_at DESC LIMIT ");
    qb_list.push_bind(limit);
    qb_list.push(" OFFSET ");
    qb_list.push_bind(offset);

    let outlets = qb_list.build_query_as::<Outlet>().fetch_all(pool).await?;

    Ok((outlets, total))
}

pub async fn update_outlet<'e, E>(
    executor: E,
    id: OutletId,
    req: UpdateOutletRequest,
) -> Result<Outlet, sqlx::Error>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    // Build dynamic update query based on provided fields
    // For simplicity, we'll update all fields (NULL for unchanged)
    sqlx::query_as!(
        Outlet,
        r#"
        UPDATE outlets
        SET
            name = COALESCE($2, name),
            outlet_type = COALESCE($3, outlet_type),
            phone = COALESCE($4, phone),
            email = COALESCE($5, email),
            address = COALESCE($6, address),
            city = COALESCE($7, city),
            state = COALESCE($8, state),
            pincode = COALESCE($9, pincode),
            pan_number = COALESCE($10, pan_number),
            gst_number = COALESCE($11, gst_number),
            aadhar_number = COALESCE($12, aadhar_number),
            brand_name = COALESCE($13, brand_name),
            sales_person_name = COALESCE($14, sales_person_name),
            sales_person_number = COALESCE($15, sales_person_number),
            account_holder_name = COALESCE($16, account_holder_name),
            bank_name = COALESCE($17, bank_name),
            bank_branch_name = COALESCE($18, bank_branch_name),
            bank_account_number = COALESCE($19, bank_account_number),
            ifsc_code = COALESCE($20, ifsc_code),
            account_type = COALESCE($21, account_type),
            org_id = COALESCE($22, org_id)
        WHERE id = $1
        RETURNING
            id as "id: OutletId",
            name,
            outlet_type as "outlet_type: OutletType",
            phone,
            email,
            address,
            city,
            state,
            pincode,
            pan_number,
            gst_number,
            aadhar_number,
            brand_name,
            sales_person_name,
            sales_person_number,
            account_holder_name,
            bank_name,
            bank_branch_name,
            bank_account_number,
            ifsc_code,
            account_type,
            parent_id as "parent_id: OutletId",
            org_id as "org_id: crate::business::metadata::OrganizationId",
            created_at as "created_at!",
            updated_at as "updated_at!",
            deleted_at
        "#,
        id.0,
        req.name,
        req.outlet_type.map(|t| t.to_string()),
        req.phone,
        req.email,
        req.address,
        req.city,
        req.state,
        req.pincode,
        req.pan_number,
        req.gst_number,
        req.aadhar_number,
        req.brand_name,
        req.sales_person_name,
        req.sales_person_number,
        req.account_holder_name,
        req.bank_name,
        req.bank_branch_name,
        req.bank_account_number,
        req.ifsc_code,
        req.account_type,
        req.org_id.map(|id| id.0)
    )
    .fetch_one(executor)
    .await
}

// Soft delete - sets deleted_at timestamp
pub async fn delete_outlet(pool: &PgPool, id: OutletId) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        UPDATE outlets
        SET deleted_at = NOW()
        WHERE id = $1 AND deleted_at IS NULL
        "#,
        id.0
    )
    .execute(pool)
    .await?;

    Ok(())
}

// Hard delete - permanently removes outlet (admin only)
pub async fn hard_delete_outlet(pool: &PgPool, id: OutletId) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        DELETE FROM outlets
        WHERE id = $1
        "#,
        id.0
    )
    .execute(pool)
    .await?;

    Ok(())
}

// Restore soft-deleted outlet
pub async fn restore_outlet(pool: &PgPool, id: OutletId) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        UPDATE outlets
        SET deleted_at = NULL
        WHERE id = $1 AND deleted_at IS NOT NULL
        "#,
        id.0
    )
    .execute(pool)
    .await?;

    Ok(())
}
pub async fn check_outlet_name_exists(
    pool: &PgPool,
    org_id: crate::business::metadata::OrganizationId,
    name: &str,
) -> Result<bool, sqlx::Error> {
    let exists = sqlx::query!(
        r#"
        SELECT EXISTS(
            SELECT 1 FROM outlets
            WHERE org_id = $1
            AND LOWER(name) = LOWER($2)
            AND deleted_at IS NULL
        ) as "exists!"
        "#,
        org_id.0,
        name
    )
    .fetch_one(pool)
    .await?
    .exists;

    Ok(exists)
}

pub async fn check_outlet_name_exists_exclude_id(
    pool: &PgPool,
    org_id: crate::business::metadata::OrganizationId,
    name: &str,
    exclude_id: OutletId,
) -> Result<bool, sqlx::Error> {
    let exists = sqlx::query!(
        r#"
        SELECT EXISTS(
            SELECT 1 FROM outlets
            WHERE org_id = $1
            AND LOWER(name) = LOWER($2)
            AND id != $3
            AND deleted_at IS NULL
        ) as "exists!"
        "#,
        org_id.0,
        name,
        exclude_id.0
    )
    .fetch_one(pool)
    .await?
    .exists;

    Ok(exists)
}
