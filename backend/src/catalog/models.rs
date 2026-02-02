use crate::business::metadata::{ProductCategory, ProductId};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: ProductId,
    pub name: String,
    pub category: ProductCategory,
    pub description: Option<String>,
    pub base_price: Decimal,
    pub tax_percentage: Decimal,
    pub threshold: i32,
    pub warning_percentage: i32,
    pub danger_percentage: i32,
    pub brand_name: String,
    pub dimensions: Option<String>,
    pub filled_weight: Option<Decimal>,
    pub warranty_months: i32,
    pub grace_months: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub category: ProductCategory,
    pub description: Option<String>,
    pub base_price: Decimal,
    pub tax_percentage: Decimal,
    pub threshold: i32,
    pub warning_percentage: i32,
    pub danger_percentage: i32,
    pub brand_name: String,
    pub dimensions: Option<String>,
    #[serde(default)]
    pub filled_weight: Option<Decimal>,
    pub warranty_months: i32,
    pub grace_months: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub category: Option<ProductCategory>,
    pub description: Option<String>,
    pub base_price: Option<Decimal>,
    pub tax_percentage: Option<Decimal>,
    pub threshold: Option<i32>,
    pub warning_percentage: Option<i32>,
    pub danger_percentage: Option<i32>,
    pub brand_name: Option<String>,
    pub dimensions: Option<String>,
    pub filled_weight: Option<Decimal>,
    pub warranty_months: Option<i32>,
    pub grace_months: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct ListProductsQuery {
    pub category: Option<ProductCategory>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
