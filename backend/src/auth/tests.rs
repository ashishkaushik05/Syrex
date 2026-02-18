use super::models::NewUser;
use super::service;
use sqlx::PgPool;
use uuid::Uuid;

async fn setup_db() -> PgPool {
    dotenvy::dotenv().ok();
    let settings = crate::config::Settings::new().expect("Failed to load config");
    crate::db::init_pool(&settings.database)
        .await
        .expect("Failed to init pool")
}

#[tokio::test]
async fn test_session_lifecycles() {
    let pool = setup_db().await;

    // Generate unique user to avoid conflict
    let unique_id = Uuid::new_v4().as_u128() % 1000000;
    let phone = format!("+91{}", 9000000000u64 + unique_id as u64);
    let password = "password123";

    println!("Testing with phone: {}", phone);

    // 1. Create User
    let new_user = NewUser {
        phone: phone.clone(),
        password: password.to_string(),
    };
    let user = service::register_user(&pool, new_user)
        .await
        .expect("Failed to register");

    // 2. Login 1
    let s1 = service::login(&pool, Some(phone.clone()), None, password)
        .await
        .expect("Login 1 failed");
    let sessions = service::list_sessions(&pool, user.id)
        .await
        .expect("List failed");
    assert_eq!(sessions.len(), 1, "Should have 1 session");

    // 3. Login 4 more times (Total 5)
    for i in 2..=5 {
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await; // Ensure distinct timestamps
        service::login(&pool, Some(phone.clone()), None, password)
            .await
            .unwrap_or_else(|_| panic!("Login {} failed", i));
    }
    let sessions = service::list_sessions(&pool, user.id)
        .await
        .expect("List failed 5");
    assert_eq!(sessions.len(), 5, "Should have 5 sessions");

    // 4. Login 6th time (Should prune oldest - s1)
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    let s6 = service::login(&pool, Some(phone.clone()), None, password)
        .await
        .expect("Login 6 failed");

    let sessions = service::list_sessions(&pool, user.id)
        .await
        .expect("List failed 6");
    assert_eq!(
        sessions.len(),
        5,
        "Should still have 5 sessions (max limit)"
    );

    // Validate s1 is gone
    let s1_exists = sessions.iter().any(|s| s.id == s1.id);
    assert!(!s1_exists, "Oldest session s1 should have been redacted");

    // Validate s6 is present
    let s6_exists = sessions.iter().any(|s| s.id == s6.id);
    assert!(s6_exists, "Newest session s6 should be present");

    // 5. Revoke s6
    service::revoke_session(&pool, &s6.id.to_string())
        .await
        .expect("Revoke failed");
    let sessions = service::list_sessions(&pool, user.id)
        .await
        .expect("List failed after revoke");
    assert_eq!(sessions.len(), 4, "Should have 4 sessions after revoke");

    // 6. Renew a remaining session
    let s_remain = &sessions[0];
    let old_expiry = s_remain.expires_at;

    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    let s_renewed = service::renew_session(&pool, &s_remain.id.to_string())
        .await
        .expect("Renew failed");

    assert!(
        s_renewed.expires_at > old_expiry,
        "Expiry should be extended"
    );
    assert_eq!(s_renewed.id, s_remain.id, "ID should match");

    println!("Session management tests passed successfully!");
}
