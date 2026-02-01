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
            parent_id
        )
        VALUES (
            $1, $2, $3, $4, $5,
            $6, $7, $8, $9,
            $10, $11, $12,
            $13,
            $14, $15,
            $16, $17, $18,
            $19, $20, $21,
            $22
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
            created_at as "created_at!",
            updated_at as "updated_at!"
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
        req.parent_id.map(|id| id.0)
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
            created_at as "created_at!",
            updated_at as "updated_at!"
        FROM outlets
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

pub async fn list_outlets(pool: &PgPool) -> Result<Vec<Outlet>, sqlx::Error> {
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
            created_at as "created_at!",
            updated_at as "updated_at!"
        FROM outlets
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(pool)
    .await
}

pub async fn update_outlet(
    pool: &PgPool,
    id: OutletId,
    req: UpdateOutletRequest,
) -> Result<Outlet, sqlx::Error> {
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
            account_type = COALESCE($21, account_type)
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
            created_at as "created_at!",
            updated_at as "updated_at!"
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
        req.account_type
    )
    .fetch_one(pool)
    .await
}

pub async fn delete_outlet(pool: &PgPool, id: OutletId) -> Result<(), sqlx::Error> {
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
