use crate::common::{create_authed_user, spawn_app};
use backend::auth::models::UpdateProfileRequest;
use backend::business::metadata::UserRole;

mod common;

#[actix_web::test]
async fn test_user_lifecycle() {
    let app = spawn_app().await;
    let client = reqwest::Client::new();

    let (admin_token, _admin_id) = create_authed_user(&app, UserRole::Admin).await;

    // 1. Get Me
    let response = client
        .get(format!("{}/auth/me", app.address))
        .header("Authorization", &format!("Bearer {}", admin_token))
        .send()
        .await
        .expect("Failed to execute request");

    assert!(response.status().is_success());

    // 2. Update Profile
    let update_req = UpdateProfileRequest {
        name: Some("Updated Admin".to_string()),
        email: None,
        avatar_url: None,
    };

    let response = client
        .patch(format!("{}/auth/me", app.address))
        .header("Authorization", &format!("Bearer {}", admin_token))
        .json(&update_req)
        .send()
        .await
        .expect("Failed to execute request");

    assert!(response.status().is_success());
}
