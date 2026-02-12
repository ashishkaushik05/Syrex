use crate::common::{create_authed_user, spawn_app};
mod common;

use backend::business::metadata::UserRole;

#[actix_web::test]
async fn test_iam_roles() {
    let app = spawn_app().await;
    let client = reqwest::Client::new();

    let (admin_token, _admin_id) = create_authed_user(&app, UserRole::Admin).await;

    // 1. List Roles (assuming endpoint exists)
    let _response = client
        .get(format!("{}/api/v1/iam/roles", app.address))
        .header("Authorization", &format!("Bearer {}", admin_token))
        .send()
        .await
        .expect("Failed to execute request");

    // assert!(response.status().is_success());
}
