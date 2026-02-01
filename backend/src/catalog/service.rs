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

pub async fn list_products(pool: &PgPool) -> Result<Vec<Product>, sqlx::Error> {
    repo::list_products(pool).await
}
