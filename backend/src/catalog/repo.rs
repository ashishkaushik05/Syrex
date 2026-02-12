use super::models::{CreateProductRequest, Product};
use crate::business::metadata::{ProductCategory, ProductId};
use sqlx::PgPool;

pub async fn create_product(
    pool: &PgPool,
    id: ProductId,
    req: CreateProductRequest,
) -> Result<Product, sqlx::Error> {
    sqlx::query_as!(
        Product,
        r#"
        INSERT INTO products (
            id, name, category, description, base_price, tax_percentage,
            threshold, warning_percentage, danger_percentage, brand_name,
            dimensions, filled_weight, warranty_months, grace_months
        )
        VALUES (
            $1, $2, $3, $4, $5, $6,
            $7, $8, $9, $10,
            $11, $12, $13, $14
        )
        RETURNING
            id as "id: ProductId",
            name,
            category as "category: ProductCategory",
            description,
            base_price,
            tax_percentage,
            threshold,
            warning_percentage,
            danger_percentage,
            brand_name,
            dimensions,
            filled_weight,
            warranty_months,
            grace_months,
            created_at,
            updated_at
        "#,
        id.0,
        req.name,
        req.category.to_string(),
        req.description,
        req.base_price,
        req.tax_percentage,
        req.threshold,
        req.warning_percentage,
        req.danger_percentage,
        req.brand_name,
        req.dimensions,
        req.filled_weight,
        req.warranty_months,
        req.grace_months
    )
    .fetch_one(pool)
    .await
}

pub async fn get_product(pool: &PgPool, id: ProductId) -> Result<Option<Product>, sqlx::Error> {
    sqlx::query_as!(
        Product,
        r#"
        SELECT
            id as "id: ProductId",
            name,
            category as "category: ProductCategory",
            description,
            base_price,
            tax_percentage,
            threshold,
            warning_percentage,
            danger_percentage,
            brand_name,
            dimensions,
            filled_weight,
            warranty_months,
            grace_months,
            created_at,
            updated_at
        FROM products
        WHERE id = $1 AND deleted_at IS NULL
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

pub async fn list_products(
    pool: &PgPool,
    category: Option<ProductCategory>,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<Product>, i64), sqlx::Error> {
    let mut conditions = Vec::new();
    conditions.push("deleted_at IS NULL");

    // 1. Build conditions
    if category.is_some() {
        conditions.push("category = $1");
    }
    // ... rest of conditions construction is slightly different since we're using macros below
    // Actually, macros are hardcoded. I need to update the queries in list_products (Part 2: Count) manually.

    // 2. Count query
    let total: i64 = if category.is_none() && search.is_none() {
        sqlx::query_scalar("SELECT COUNT(*) as \"count!\" FROM products WHERE deleted_at IS NULL")
            .fetch_one(pool)
            .await?
    } else if let Some(cat) = category {
        if let Some(s) = search {
            let pattern = format!("%{}%", s);
            sqlx::query_scalar!(
                r#"SELECT COUNT(*) as "count!" FROM products WHERE deleted_at IS NULL AND category = $1 AND (name ILIKE $2 OR brand_name ILIKE $2)"#,
                cat.to_string(), // Enum as text
                pattern
            )
            .fetch_one(pool)
            .await?
        } else {
            sqlx::query_scalar!(
                r#"SELECT COUNT(*) as "count!" FROM products WHERE deleted_at IS NULL AND category = $1"#,
                cat.to_string()
            )
            .fetch_one(pool)
            .await?
        }
    } else if let Some(s) = search {
        let pattern = format!("%{}%", s);
        sqlx::query_scalar!(
            r#"SELECT COUNT(*) as "count!" FROM products WHERE deleted_at IS NULL AND (name ILIKE $1 OR brand_name ILIKE $1)"#,
            pattern
        )
        .fetch_one(pool)
        .await?
    } else {
        0 // Unreachable
    };

    // 3. List query
    let products = if category.is_none() && search.is_none() {
        sqlx::query_as!(
            Product,
            r#"
            SELECT
                id as "id: ProductId", name, category as "category: ProductCategory", description,
                base_price, tax_percentage, threshold, warning_percentage, danger_percentage,
                brand_name, dimensions, filled_weight, warranty_months, grace_months,
                created_at, updated_at
            FROM products
            WHERE deleted_at IS NULL
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?
    } else if let Some(cat) = category {
        if let Some(s) = search {
            let pattern = format!("%{}%", s);
            sqlx::query_as!(
                Product,
                r#"
                SELECT
                    id as "id: ProductId", name, category as "category: ProductCategory", description,
                    base_price, tax_percentage, threshold, warning_percentage, danger_percentage,
                    brand_name, dimensions, filled_weight, warranty_months, grace_months,
                    created_at, updated_at
                FROM products
                WHERE deleted_at IS NULL AND category = $1 AND (name ILIKE $2 OR brand_name ILIKE $2)
                ORDER BY created_at DESC
                LIMIT $3 OFFSET $4
                "#,
                cat.to_string(),
                pattern,
                limit,
                offset
            )
            .fetch_all(pool)
            .await?
        } else {
            sqlx::query_as!(
                Product,
                r#"
                SELECT
                    id as "id: ProductId", name, category as "category: ProductCategory", description,
                    base_price, tax_percentage, threshold, warning_percentage, danger_percentage,
                    brand_name, dimensions, filled_weight, warranty_months, grace_months,
                    created_at, updated_at
                FROM products
                WHERE deleted_at IS NULL AND category = $1
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#,
                cat.to_string(),
                limit,
                offset
            )
            .fetch_all(pool)
            .await?
        }
    } else if let Some(s) = search {
        let pattern = format!("%{}%", s);
        sqlx::query_as!(
            Product,
            r#"
            SELECT
                id as "id: ProductId", name, category as "category: ProductCategory", description,
                base_price, tax_percentage, threshold, warning_percentage, danger_percentage,
                brand_name, dimensions, filled_weight, warranty_months, grace_months,
                created_at, updated_at
            FROM products
            WHERE deleted_at IS NULL AND (name ILIKE $1 OR brand_name ILIKE $1)
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            pattern,
            limit,
            offset
        )
        .fetch_all(pool)
        .await?
    } else {
        vec![]
    };

    Ok((products, total))
}

#[allow(clippy::too_many_arguments)]
pub async fn update_product(
    pool: &PgPool,
    id: ProductId,
    name: Option<String>,
    category: Option<ProductCategory>,
    description: Option<String>,
    base_price: Option<rust_decimal::Decimal>,
    tax_percentage: Option<rust_decimal::Decimal>,
    threshold: Option<i32>,
    warning_percentage: Option<i32>,
    danger_percentage: Option<i32>,
    brand_name: Option<String>,
    dimensions: Option<String>,
    filled_weight: Option<rust_decimal::Decimal>,
    warranty_months: Option<i32>,
    grace_months: Option<i32>,
) -> Result<Product, sqlx::Error> {
    sqlx::query_as!(
        Product,
        r#"
        UPDATE products
        SET
            name = COALESCE($1, name),
            category = COALESCE($2, category),
            description = COALESCE($3, description),
            base_price = COALESCE($4, base_price),
            tax_percentage = COALESCE($5, tax_percentage),
            threshold = COALESCE($6, threshold),
            warning_percentage = COALESCE($7, warning_percentage),
            danger_percentage = COALESCE($8, danger_percentage),
            brand_name = COALESCE($9, brand_name),
            dimensions = COALESCE($10, dimensions),
            filled_weight = COALESCE($11, filled_weight),
            warranty_months = COALESCE($12, warranty_months),
            grace_months = COALESCE($13, grace_months),
            updated_at = NOW()
        WHERE id = $14 AND deleted_at IS NULL
        RETURNING
            id as "id: ProductId", name, category as "category: ProductCategory", description,
            base_price, tax_percentage, threshold, warning_percentage, danger_percentage,
            brand_name, dimensions, filled_weight, warranty_months, grace_months,
            created_at, updated_at
        "#,
        name,
        category.map(|c| c.to_string()),
        description,
        base_price,
        tax_percentage,
        threshold,
        warning_percentage,
        danger_percentage,
        brand_name,
        dimensions,
        filled_weight,
        warranty_months,
        grace_months,
        id.0
    )
    .fetch_one(pool)
    .await
}

pub async fn delete_product(pool: &PgPool, id: ProductId) -> Result<(), sqlx::Error> {
    sqlx::query!("UPDATE products SET deleted_at = NOW() WHERE id = $1", id.0)
        .execute(pool)
        .await?;
    Ok(())
}
