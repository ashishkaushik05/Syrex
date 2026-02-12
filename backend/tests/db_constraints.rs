use crate::common::spawn_app;
use backend::business::metadata::{OutletType, ProductCategory};
use chrono::{Duration, Utc};
use uuid::Uuid;

mod common;

#[actix_web::test]
async fn test_asset_scrapped_constraint() {
    let app = spawn_app().await;

    // Setup dependencies
    let product_id = Uuid::new_v4();
    let product_name = format!("Test Product {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO products (id, name, category, brand_name) VALUES ($1, $2, $3, 'Test Brand')",
        product_id,
        product_name,
        ProductCategory::SolarBattery as ProductCategory
    )
    .execute(&app.db_pool)
    .await
    .expect("Failed to create product");

    let outlet_id = Uuid::new_v4();
    let outlet_name = format!("Test Outlet {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO outlets (id, name, outlet_type, phone) VALUES ($1, $2, $3, '1234567890')",
        outlet_id,
        outlet_name,
        OutletType::Dealer as OutletType
    )
    .execute(&app.db_pool)
    .await
    .expect("Failed to create outlet");

    // Test 1: Invalid Scrapped State (Status=Scrapped, Condition=New) -> Should Fail
    let asset_id_fail = Uuid::new_v4();
    let sn_fail = format!("SN-FAIL-{}", Uuid::new_v4());
    let result = sqlx::query!(
        r#"
        INSERT INTO assets (id, product_id, current_outlet_id, serial_number, status, condition)
        VALUES ($1, $2, $3, $4, 'scrapped', 'new')
        "#,
        asset_id_fail,
        product_id,
        outlet_id,
        sn_fail
    )
    .execute(&app.db_pool)
    .await;

    assert!(result.is_err(), "Should catch invalid scrapped state");

    // Test 2: Valid Scrapped State (Status=Scrapped, Condition=Scrapped) -> Should Succeed
    let asset_id_pass = Uuid::new_v4();
    let sn_pass = format!("SN-PASS-{}", Uuid::new_v4());
    let result = sqlx::query!(
        r#"
        INSERT INTO assets (id, product_id, current_outlet_id, serial_number, status, condition)
        VALUES ($1, $2, $3, $4, 'scrapped', 'scrapped')
        "#,
        asset_id_pass,
        product_id,
        outlet_id,
        sn_pass
    )
    .execute(&app.db_pool)
    .await;

    result.expect("Should allow valid scrapped state");
}

#[actix_web::test]
async fn test_warranty_date_constraint() {
    let app = spawn_app().await;

    // Fetch workflow definition
    let (def_id, state_id) = sqlx::query_as::<_, (Uuid, Uuid)>(
        "SELECT d.id, s.id 
         FROM workflow_definitions d 
         JOIN workflow_states s ON s.workflow_definition_id = d.id 
         WHERE d.key = 'warranty_claim' AND s.key = 'created' LIMIT 1",
    )
    .fetch_one(&app.db_pool)
    .await
    .expect("Failed to fetch workflow def/state");

    // Setup dependencies
    let product_id = Uuid::new_v4();
    let product_name = format!("Test Product {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO products (id, name, category, brand_name) VALUES ($1, $2, $3, 'Test Brand')",
        product_id,
        product_name,
        ProductCategory::SolarBattery as ProductCategory
    )
    .execute(&app.db_pool)
    .await
    .expect("Failed to create product");

    let outlet_id = Uuid::new_v4();
    let outlet_name = format!("Test Outlet {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO outlets (id, name, outlet_type, phone) VALUES ($1, $2, $3, '1234567890')",
        outlet_id,
        outlet_name,
        OutletType::Dealer as OutletType
    )
    .execute(&app.db_pool)
    .await
    .expect("Failed to create outlet");

    let asset_id = Uuid::new_v4();
    let sn = format!("SN-WARRANTY-{}", Uuid::new_v4());
    sqlx::query!(
        r#"
        INSERT INTO assets (id, product_id, current_outlet_id, serial_number, status, condition)
        VALUES ($1, $2, $3, $4, 'sold', 'new')
        "#,
        asset_id,
        product_id,
        outlet_id,
        sn
    )
    .execute(&app.db_pool)
    .await
    .expect("Failed to create asset");

    // Test 1: Invalid Dates (Expiry < Purchase) -> Should Fail
    let warranty_id_fail = Uuid::new_v4();
    let instance_id_fail = Uuid::new_v4();

    // Create workflow instance first
    sqlx::query!(
        "INSERT INTO workflow_instances (id, workflow_definition_id, current_state_id, entity_type, entity_id) VALUES ($1, $2, $3, 'warranty', $4)",
        instance_id_fail, def_id, state_id, warranty_id_fail
    )
    .execute(&app.db_pool)
    .await
    .expect("Failed to create workflow instance");

    let purchase_date = Utc::now().date_naive();
    let expiry_date = purchase_date - Duration::days(1);

    let result = sqlx::query!(
        r#"
        INSERT INTO warranties (id, asset_id, outlet_id, workflow_instance_id, notes, customer_name, customer_phone, purchase_date, warranty_expiry)
        VALUES ($1, $2, $3, $4, 'Note', 'Cust', '123', $5, $6)
        "#,
        warranty_id_fail,
        asset_id,
        outlet_id,
        instance_id_fail,
        purchase_date,
        expiry_date
    )
    .execute(&app.db_pool)
    .await;

    assert!(result.is_err(), "Should catch invalid warranty dates");

    // Test 2: Valid Dates (Expiry > Purchase) -> Should Succeed
    let warranty_id_pass = Uuid::new_v4();
    let instance_id_pass = Uuid::new_v4();

    // Create workflow instance
    sqlx::query!(
        "INSERT INTO workflow_instances (id, workflow_definition_id, current_state_id, entity_type, entity_id) VALUES ($1, $2, $3, 'warranty', $4)",
        instance_id_pass, def_id, state_id, warranty_id_pass
    )
    .execute(&app.db_pool)
    .await
    .expect("Failed to create workflow instance");

    let valid_expiry = purchase_date + Duration::days(365);

    let result = sqlx::query!(
        r#"
        INSERT INTO warranties (id, asset_id, outlet_id, workflow_instance_id, notes, customer_name, customer_phone, purchase_date, warranty_expiry)
        VALUES ($1, $2, $3, $4, 'Note', 'Cust', '123', $5, $6)
        "#,
        warranty_id_pass,
        asset_id,
        outlet_id,
        instance_id_pass,
        purchase_date,
        valid_expiry
    )
    .execute(&app.db_pool)
    .await;

    assert!(result.is_ok(), "Should allow valid warranty dates");
}
