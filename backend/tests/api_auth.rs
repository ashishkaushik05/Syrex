use actix_web::{http::StatusCode, test};
use backend::auth::models::{LoginRequest, NewUser};
use uuid::Uuid;

mod common;

#[actix_web::test]
async fn test_auth_flow_and_batch_assign() {
    let app = common::spawn_app().await;
    let service = common::create_test_service(&app).await;

    // 1. Register Admin User
    let phone = format!("9{}", (Uuid::new_v4().as_u128() % 1000000000));
    // Ensure length is 10
    let phone = format!("{:0<10}", phone);
    let password = "password123";

    let new_user = NewUser {
        phone: phone.clone(),
        password: password.to_string(),
    };

    // We can use JSON now since NewUser derives Serialize
    let req = test::TestRequest::post()
        .uri("/auth/users")
        .set_json(&new_user)
        .to_request();

    let resp = test::call_service(&service, req).await;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = test::read_body(resp).await;
        println!("Register Failed: Status: {}, Body: {:?}", status, body);
        panic!("Register failed: {}", status);
    }
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Fetch user manually to get ID, as register returns empty body
    let user = sqlx::query_as!(
        backend::auth::models::User,
        r#"
        SELECT id, phone, name, email, avatar_url, status, created_at
        FROM users 
        WHERE phone = $1
        "#,
        phone
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();

    // 2. Login
    let login_req = LoginRequest {
        phone: Some(phone.clone()),
        email: None,
        password: password.to_string(), // LoginRequest takes String, not Secret
    };

    let req = test::TestRequest::post()
        .uri("/auth/login")
        .set_json(&login_req)
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    let body: serde_json::Value = test::read_body_json(resp).await;
    let token = body
        .get("token")
        .expect("Token not found")
        .as_str()
        .unwrap()
        .to_string();

    // 3. Batch Assign (Admin Only)
    // We need to setup an Org and Roles first.
    // Direct DB access for setup to keep test focused.
    let org_id = Uuid::new_v4();
    let org_name = format!("Test Batch Org {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO organizations (id, name, type) VALUES ($1, $2, 'outlet')",
        org_id,
        org_name
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    let role_id = Uuid::new_v4();
    let role_name = format!("Test Role {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO roles (id, name) VALUES ($1, $2)",
        role_id,
        role_name
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    // Inject permission for test
    // let perm_key = "users.write";
    // For manual setup, we'd need to insert permission.
    // Since create_authed_user inserts specific permissions, we might need 'users.assign' or similar if logic checks it.
    // The handler checks Permissions::UsersWrite (users.write).

    // We already have 'users.write' from `create_authed_user`.

    let batch_req = serde_json::json!({
        "user_ids": vec![user.id],
        "target_org_id": org_id,
        "role_ids": vec![role_id]
    });

    // Retry Request
    // Note: This might fail if the user doesn't have permissions.

    // Note: This might fail if the user doesn't have permissions.
    // The registered user is likely a basic user.
    // We should manually elevate permissions in DB for this test user to allow them to batch assign.
    // Permission required: usually `users.manage` or similar?
    // Actually `batch-assign` is likely protected by `users.write` or similar.
    // Let's assume for now we need to inject permission.

    // Inject permission for test
    let perm_key = "users:write";
    let perm_id = Uuid::new_v4();
    sqlx::query!("INSERT INTO permissions (id, key, description) VALUES ($1, $2, 'Batch Assign') ON CONFLICT (key) DO UPDATE SET key=EXCLUDED.key RETURNING id", perm_id, perm_key)
        .fetch_one(&app.db_pool).await.unwrap();

    // Assign this permission to the user via a role or directly?
    // Our RBAC is Role -> Permission. User -> Role.
    // Let's create an Admin Role and assign to user.
    let admin_role_id = Uuid::new_v4();
    let admin_role_name = format!("Test Admin {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO roles (id, name) VALUES ($1, $2)",
        admin_role_id,
        admin_role_name
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    // Link Role -> Perm (need to find perm id if existing or use the one we upserted)
    // The ON CONFLICT returning might be tricky with sqlx macros if not consistent.
    // Proper way: SELECT id FROM permissions WHERE key = 'users.write'
    let pid = sqlx::query!("SELECT id FROM permissions WHERE key = $1", perm_key)
        .fetch_one(&app.db_pool)
        .await
        .unwrap()
        .id;

    sqlx::query!(
        "INSERT INTO role_permissions (role_id, permission_id) VALUES ($1, $2)",
        admin_role_id,
        pid
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    // Assign Admin Role to User
    sqlx::query!(
        "INSERT INTO user_role_assignments (user_id, role_id, org_id) VALUES ($1, $2, $3)",
        user.id,
        admin_role_id,
        org_id
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    // Retry Request
    let req = test::TestRequest::post()
        .uri("/auth/users/batch-assign")
        .insert_header(("Authorization", format!("Bearer {}", token)))
        // We need to pass Org-Id header if OrgContextMiddleware is active?
        // Or does the middleware extract from token?
        // Let's try without first.
        .set_json(&batch_req)
        .to_request();

    let resp = test::call_service(&service, req).await;

    // Debugging: if it fails with 403, we know why.
    if !resp.status().is_success() {
        let body = test::read_body(resp).await;
        println!("Batch Assign Failed: {:?}", body);
        panic!("Batch Assign failed");
    }
    // assert_eq!(resp.status(), StatusCode::OK);
}
