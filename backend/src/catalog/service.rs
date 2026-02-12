use super::models::{CreateProductRequest, Product};
use super::repo;
use crate::business::metadata::ProductId;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_product(
    pool: &PgPool,
    req: CreateProductRequest,
) -> Result<Product, sqlx::Error> {
    let id = ProductId(Uuid::new_v4());
    repo::create_product(pool, id, req).await
}

pub async fn get_product(pool: &PgPool, id: ProductId) -> Result<Option<Product>, sqlx::Error> {
    repo::get_product(pool, id).await
}

pub async fn list_products(
    pool: &PgPool,
    category: Option<crate::business::metadata::ProductCategory>,
    search: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Product>, i64), sqlx::Error> {
    repo::list_products(
        pool,
        category,
        search.as_deref(),
        limit.unwrap_or(20).min(100),
        offset.unwrap_or(0),
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_product(
    pool: &PgPool,
    id: ProductId,
    name: Option<String>,
    category: Option<crate::business::metadata::ProductCategory>,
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
    repo::update_product(
        pool,
        id,
        name,
        category,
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
    )
    .await
}

pub async fn delete_product(pool: &PgPool, id: ProductId) -> Result<(), sqlx::Error> {
    repo::delete_product(pool, id).await
}
