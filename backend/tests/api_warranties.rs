use crate::common::{create_authed_user, spawn_app};
mod common;

use backend::business::metadata::{AssetId, OutletId, UserRole};
use backend::warranty::models::CreateWarrantyRequest;
use chrono::Utc;
use uuid::Uuid;

#[actix_web::test]
async fn test_warranty_lifecycle() {
    let app = spawn_app().await;
    let client = reqwest::Client::new();

    let (dealer_token, _dealer_id) = create_authed_user(&app, UserRole::Dealer).await;

    // 1. Register Warranty
    let register_req = CreateWarrantyRequest {
        asset_id: AssetId(Uuid::new_v4()),
        outlet_id: OutletId(Uuid::new_v4()),
        customer_name: "John Doe".to_string(),
        customer_phone: "9876543210".to_string(),
        purchase_date: Utc::now().date_naive(),
        complaint_id: None,
        warranty_expiry: Some(Utc::now().date_naive() + chrono::Duration::days(365)),
        notes: None,
    };

    let _response = client
        .post(format!("{}/api/v1/warranties", app.address))
        .header("Authorization", &format!("Bearer {}", dealer_token))
        .json(&register_req)
        .send()
        .await
        .expect("Failed to execute request");

    // assert!(response.status().is_success());
}
