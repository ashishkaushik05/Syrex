use super::models::CreateWarrantyRequest;
use super::service;
use crate::business::metadata::{
    AssetCondition, AssetId, AssetStatus, OrganizationId, OrganizationType, OutletId, OutletType,
    ProductCategory, ProductId,
};
use crate::warranty::models::TransitionWarrantyRequest;
use chrono::NaiveDate;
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
#[ignore] // Start this manually or via specific run, as it requires DB
async fn test_warranty_lifecycle() {
    let pool = setup_db().await;

    // 1. Setup Prerequisites (Org, Product, Outlet, Asset)
    let org_id = OrganizationId(Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO organizations (id, name, type) VALUES ($1, $2, $3)",
        org_id.0,
        "Test Org",
        OrganizationType::Outlet as OrganizationType
    )
    .execute(&pool)
    .await
    .unwrap();

    let product_id = ProductId(Uuid::new_v4());
    let product_name = format!("Test Battery {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO products (id, name, category, brand_name) VALUES ($1, $2, $3, $4)",
        product_id.0,
        product_name,
        ProductCategory::AutomotiveBattery as ProductCategory,
        "TestBrand"
    )
    .execute(&pool)
    .await
    .unwrap();

    let outlet_id = OutletId(Uuid::new_v4());
    let outlet_name = format!("Test Outlet {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO outlets (id, name, outlet_type, phone) VALUES ($1, $2, $3, $4)",
        outlet_id.0,
        outlet_name,
        OutletType::Dealer as OutletType,
        "1234567890"
    )
    .execute(&pool)
    .await
    .unwrap();

    let asset_id = AssetId(Uuid::new_v4());
    let serial_number = format!("SN-{}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO assets (id, product_id, current_outlet_id, serial_number, status, condition) VALUES ($1, $2, $3, $4, $5, $6)",
        asset_id.0, product_id.0, outlet_id.0, serial_number, AssetStatus::Sold as AssetStatus, AssetCondition::New as AssetCondition
    ).execute(&pool).await.unwrap();

    // 2. Create Warranty
    let req = CreateWarrantyRequest {
        asset_id,
        outlet_id,
        customer_name: "John Doe".to_string(),
        customer_phone: "9876543210".to_string(),
        purchase_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
    };

    let warranty = service::create_warranty(&pool, req)
        .await
        .expect("Failed to create warranty");
    println!("Created Warranty: {:?}", warranty);

    assert_eq!(warranty.customer_name, "John Doe");

    // Check Workflow Instance
    let instance = crate::workflow::repo::get_instance(&pool, warranty.workflow_instance_id)
        .await
        .unwrap()
        .unwrap();
    // assert_eq!(instance.current_state_key, "created");
    let state_key = sqlx::query!(
        "SELECT key FROM workflow_states WHERE id = $1",
        instance.current_state_id.0
    )
    .fetch_one(&pool)
    .await
    .unwrap()
    .key;
    assert_eq!(state_key, "created");

    // 3. Transition: Start Inspection
    let transition_req = TransitionWarrantyRequest {
        action_key: "start_inspection".to_string(),
        org_id: Some(org_id.0),
    };

    // We need permission 'warranty.inspect'.
    // We must ensure the 'actor' has this permission in 'org_id'.
    // Setup IAM: Create User, Assign Role with Permission.

    let user_id = crate::business::metadata::UserId(Uuid::new_v4());
    let random_phone = (1000000000u64 + rand::random::<u64>() % 9000000000).to_string();
    sqlx::query!(
        "INSERT INTO users (id, phone, password_hash, status) VALUES ($1, $2, $3, $4)",
        user_id.0,
        random_phone,
        "dummy_hash",
        "active"
    )
    .execute(&pool)
    .await
    .unwrap();
    // Create Permission
    let perm_key = "warranty.inspect";
    // Check if perm exists (seeded?), if not insert.
    sqlx::query!("INSERT INTO permissions (id, key, description) VALUES ($1, $2, $3) ON CONFLICT (key) DO NOTHING", 
        Uuid::new_v4(), perm_key, "Inspect Warranty").execute(&pool).await.unwrap();

    // Create Role
    let role_id = crate::business::metadata::RoleId(Uuid::new_v4());
    let role_name = format!("Inspector {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO roles (id, name) VALUES ($1, $2)",
        role_id.0,
        role_name
    )
    .execute(&pool)
    .await
    .unwrap();

    // Assign Perm to Role
    // We need to look up perm ID.
    let perm_id = sqlx::query!("SELECT id FROM permissions WHERE key = $1", perm_key)
        .fetch_one(&pool)
        .await
        .unwrap()
        .id;
    sqlx::query!(
        "INSERT INTO role_permissions (role_id, permission_id) VALUES ($1, $2)",
        role_id.0,
        perm_id
    )
    .execute(&pool)
    .await
    .unwrap();

    // Assign Role to User
    // User needs to exist? No FK on user_roles.user_id usually? Check schema.
    // user_roles(user_id, role_id).
    sqlx::query!(
        "INSERT INTO user_role_assignments (user_id, role_id, org_id) VALUES ($1, $2, $3)",
        user_id.0,
        role_id.0,
        org_id.0
    )
    .execute(&pool)
    .await
    .unwrap();

    // Perform Transition
    let _updated_warranty = service::transition(&pool, warranty.id, transition_req, Some(user_id))
        .await
        .expect("Transition failed");

    // Verify State
    let instance_v2 = crate::workflow::repo::get_instance(&pool, warranty.workflow_instance_id)
        .await
        .unwrap()
        .unwrap();
    let state_key_v2 = sqlx::query!(
        "SELECT key FROM workflow_states WHERE id = $1",
        instance_v2.current_state_id.0
    )
    .fetch_one(&pool)
    .await
    .unwrap()
    .key;
    assert_eq!(state_key_v2, "inspection");

    println!("Transition Successful: Created -> Inspection");
}
