use crate::business::metadata::{ProductCategory, ProductId};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use validator::Validate;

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

#[derive(Debug, Deserialize, Validate)]
pub struct CreateProductRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    pub category: ProductCategory,
    #[validate(length(max = 500))]
    pub description: Option<String>,
    pub base_price: Decimal,
    pub tax_percentage: Decimal,
    #[validate(range(min = 0))]
    pub threshold: i32,
    #[validate(range(min = 0, max = 100))]
    pub warning_percentage: i32,
    #[validate(range(min = 0, max = 100))]
    pub danger_percentage: i32,
    #[validate(length(max = 100))]
    pub brand_name: String,
    #[validate(length(max = 50))]
    pub dimensions: Option<String>,
    #[serde(default)]
    pub filled_weight: Option<Decimal>,
    #[validate(range(min = 0))]
    pub warranty_months: i32,
    #[validate(range(min = 0))]
    pub grace_months: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProductRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    pub category: Option<ProductCategory>,
    #[validate(length(max = 500))]
    pub description: Option<String>,
    pub base_price: Option<Decimal>,
    pub tax_percentage: Option<Decimal>,
    #[validate(range(min = 0))]
    pub threshold: Option<i32>,
    #[validate(range(min = 0, max = 100))]
    pub warning_percentage: Option<i32>,
    #[validate(range(min = 0, max = 100))]
    pub danger_percentage: Option<i32>,
    #[validate(length(max = 100))]
    pub brand_name: Option<String>,
    #[validate(length(max = 50))]
    pub dimensions: Option<String>,
    pub filled_weight: Option<Decimal>,
    #[validate(range(min = 0))]
    pub warranty_months: Option<i32>,
    #[validate(range(min = 0))]
    pub grace_months: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ListProductsQuery {
    pub category: Option<ProductCategory>,
    #[validate(length(max = 50))]
    pub search: Option<String>,
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<i64>,
    #[validate(range(min = 0))]
    pub offset: Option<i64>,
}
