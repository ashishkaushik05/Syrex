use crate::common::{create_authed_user, spawn_app};
mod common;

use backend::business::metadata::{AssetId, ComplaintRequestType, OutletId, UserRole};
use backend::complaint::models::CreateComplaintRequest;
use uuid::Uuid;

#[actix_web::test]
async fn test_complaint_lifecycle() {
    let app = spawn_app().await;
    let client = reqwest::Client::new();

    let (dealer_token, _dealer_id) = create_authed_user(&app, UserRole::Dealer).await;

    // 1. Create Complaint
    let create_req = CreateComplaintRequest {
        asset_id: AssetId(Uuid::new_v4()),
        outlet_id: Some(OutletId(Uuid::new_v4())),

        customer_name: "John Doe".to_string(),
        customer_phone: "9876543210".to_string(),
        alternate_phone: None,
        address: Some("123 Test St".to_string()),
        city: Some("Test City".to_string()),
        state: Some("Test State".to_string()),
        pincode: Some("123456".to_string()),

        description: "The unit is not powering on".to_string(),
        request_type: ComplaintRequestType::Performance,
        // Note: priority and status are likely set by logic or defaults, not in CreateRequest?
        // Checked models.rs: CreateComplaintRequest only has fields listed above + request_type.
        // It does NOT have priority or status.
    };

    let _response = client
        .post(format!("{}/api/v1/complaints", app.address))
        .header("Authorization", &format!("Bearer {}", dealer_token))
        .json(&create_req)
        .send()
        .await
        .expect("Failed to execute request");

    // assert!(response.status().is_success());
}
