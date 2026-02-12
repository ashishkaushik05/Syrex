use crate::common::spawn_app;
use backend::business::metadata::{OutletType, ProductCategory};
use uuid::Uuid;

mod common;

#[actix_web::test]
async fn test_warranty_approval_requires_test_report() {
    let app = spawn_app().await;
    let pool = &app.db_pool;

    // 1. Setup Data (Product, Outlet, Asset, Warranty, Workflow Instance)
    let product_id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO products (id, name, category, brand_name) VALUES ($1, $2, $3, 'Test Brand')",
        product_id,
        format!("Test Product {}", Uuid::new_v4()),
        ProductCategory::SolarBattery as ProductCategory
    )
    .execute(pool)
    .await
    .unwrap();

    let outlet_id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO outlets (id, name, outlet_type, phone) VALUES ($1, $2, $3, '1234567890')",
        outlet_id,
        format!("Test Outlet {}", Uuid::new_v4()),
        OutletType::Dealer as OutletType
    )
    .execute(pool)
    .await
    .unwrap();

    let asset_id = Uuid::new_v4();
    sqlx::query!(
        r#"
        INSERT INTO assets (id, product_id, current_outlet_id, serial_number, status, condition)
        VALUES ($1, $2, $3, $4, 'sold', 'new')
        "#,
        asset_id,
        product_id,
        outlet_id,
        format!("SN-INV-{}", Uuid::new_v4())
    )
    .execute(pool)
    .await
    .unwrap();

    // Fetch Def & States
    let (def_id, _s_created, s_inspection, s_approved) =
        sqlx::query_as::<_, (Uuid, Uuid, Uuid, Uuid)>(
            r#"
        SELECT d.id, s1.id, s2.id, s3.id
        FROM workflow_definitions d
        JOIN workflow_states s1 ON d.id = s1.workflow_definition_id AND s1.key = 'created'
        JOIN workflow_states s2 ON d.id = s2.workflow_definition_id AND s2.key = 'inspection'
        JOIN workflow_states s3 ON d.id = s3.workflow_definition_id AND s3.key = 'approved'
        WHERE d.key = 'warranty_claim'
        LIMIT 1
        "#,
        )
        .fetch_one(pool)
        .await
        .expect("Workflow definition not found");

    // Create Instance in 'inspection' state
    let instance_id = Uuid::new_v4();
    let warranty_id = Uuid::new_v4();

    sqlx::query!(
        "INSERT INTO workflow_instances (id, workflow_definition_id, current_state_id, entity_type, entity_id) VALUES ($1, $2, $3, 'warranty', $4)",
        instance_id, def_id, s_inspection, warranty_id
    )
    .execute(pool)
    .await
    .unwrap();

    // Create Warranty linked to instance (initially NO test_report)
    sqlx::query!(
        r#"
        INSERT INTO warranties (id, asset_id, outlet_id, workflow_instance_id, customer_name, customer_phone, purchase_date, warranty_expiry, test_report)
        VALUES ($1, $2, $3, $4, 'Cust', '123', NOW(), NOW() + INTERVAL '1 year', NULL)
        "#,
        warranty_id,
        asset_id,
        outlet_id,
        instance_id
    )
    .execute(pool)
    .await
    .unwrap();

    // 2. Setup Permissions
    // Create an Admin user (who has all permissions)
    let (_session_id, user) =
        crate::common::create_authed_user(&app, backend::business::metadata::UserRole::Admin).await;
    let user_uuid = user.id;

    // Create Organization for Outlet (IAM requirement)
    sqlx::query!(
        "INSERT INTO organizations (id, name, type) VALUES ($1, $2, 'outlet') ON CONFLICT DO NOTHING",
        outlet_id,
        "Test Outlet Org"
    )
    .execute(pool)
    .await
    .unwrap();

    // Assign Admin role to user for THIS outlet (outlet_id)
    // Find 'Admin' role ID
    let role_id: Uuid = sqlx::query_scalar!(r#"SELECT id FROM roles WHERE name = 'Admin'"#)
        .fetch_one(pool)
        .await
        .expect("Admin role not found");

    // Verify or Insert 'warranty.approve' permission
    let perm_id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO permissions (id, key, description) VALUES ($1, $2, $3) ON CONFLICT (key) DO UPDATE SET key=EXCLUDED.key RETURNING id",
        perm_id,
        "warranty.approve",
        "Approve warranties"
    )
    .fetch_one(pool)
    .await
    .unwrap();

    // Grant permission to Admin role
    sqlx::query!(
        "INSERT INTO role_permissions (role_id, permission_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        role_id,
        perm_id
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query!(
        "INSERT INTO user_role_assignments (user_id, role_id, org_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
        user_uuid,
        role_id,
        outlet_id
    )
    .execute(pool)
    .await
    .unwrap();

    // 3. Attempt Transition 'approve' -> Should FAIL due to Missing Report
    let req = backend::workflow::models::TransitionInstanceRequest {
        action_key: "approve".to_string(),
        org_id: Some(outlet_id),
    };

    let result = backend::workflow::service::transition(
        pool,
        backend::business::metadata::WorkflowInstanceId(instance_id),
        req,
        Some(backend::business::metadata::UserId(user_uuid)),
    )
    .await;

    assert!(result.is_err(), "Should fail without test report");
    let err = result.unwrap_err();
    assert!(
        err.to_string()
            .contains("Cannot approve warranty without a test report"),
        "Error was: {}",
        err
    );

    // 4. Update Warranty with Test Report
    let report_json = serde_json::json!({
        "status": "Fault Confirmed",
        "technician_notes": "Tested ok"
    });

    sqlx::query!(
        "UPDATE warranties SET test_report = $1 WHERE id = $2",
        report_json,
        warranty_id
    )
    .execute(pool)
    .await
    .unwrap();

    // 5. Attempt Transition 'approve' Again -> Should SUCCEED
    let req = backend::workflow::models::TransitionInstanceRequest {
        action_key: "approve".to_string(),
        org_id: Some(outlet_id),
    };

    let result = backend::workflow::service::transition(
        pool,
        backend::business::metadata::WorkflowInstanceId(instance_id),
        req,
        Some(backend::business::metadata::UserId(user_uuid)),
    )
    .await;

    let instance = result.expect("Should succeed with test report");
    assert_eq!(instance.current_state_id.0, s_approved);
}
