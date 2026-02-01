use super::models::{CreateProductRequest, Product};
use crate::business::metadata::{ProductCategory, ProductId};
use sqlx::PgPool;
use uuid::Uuid;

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
        req.category as ProductCategory,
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
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

pub async fn list_products(pool: &PgPool) -> Result<Vec<Product>, sqlx::Error> {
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
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(pool)
    .await
}
