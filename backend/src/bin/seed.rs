use dotenvy::dotenv;
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use sqlx::postgres::PgPoolOptions;
use std::env;
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("Connected to database.");

    // ==========================================
    // Constants — password hash for "password123"
    // ==========================================
    let password_hash = "$argon2id$v=19$m=19456,t=2,p=1$zI/V1/aOX/wNaUKy02OwPw$zs78+IQB0uSlbjFSHICUJUaCm+Vy+HCBAB4esUAgXbc";

    // ==========================================
    // All UUIDs declared up-front
    // ==========================================

    // Test Users
    let test_admin_id = Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap();
    let test_manager_id = Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap();
    let test_staff_id = Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap();

    // Test Organizations
    let test_company_id = Uuid::parse_str("10000000-0000-0000-0000-000000000001").unwrap();
    let test_region_id = Uuid::parse_str("10000000-0000-0000-0000-000000000002").unwrap();
    let test_outlet_org_id = Uuid::parse_str("10000000-0000-0000-0000-000000000003").unwrap();

    // Test Outlets
    let outlet1_id = Uuid::parse_str("20000000-0000-0000-0000-000000000001").unwrap();
    let outlet2_id = Uuid::parse_str("20000000-0000-0000-0000-000000000002").unwrap();
    let outlet3_id = Uuid::parse_str("20000000-0000-0000-0000-000000000003").unwrap();

    // Test Products
    let prod1_id = Uuid::parse_str("30000000-0000-0000-0000-000000000001").unwrap();
    let prod2_id = Uuid::parse_str("30000000-0000-0000-0000-000000000002").unwrap();

    // Test Assets
    let asset1_id = Uuid::parse_str("40000000-0000-0000-0000-000000000001").unwrap();
    let asset2_id = Uuid::parse_str("40000000-0000-0000-0000-000000000002").unwrap();

    // Syrex Hierarchy Users
    let syrex_admin_id = Uuid::parse_str("80000000-0000-0000-0000-000000000001").unwrap();
    let mgr_north_id = Uuid::parse_str("80000000-0000-0000-0000-000000000002").unwrap();
    let mgr_south_id = Uuid::parse_str("80000000-0000-0000-0000-000000000003").unwrap();
    let mgr_east_id = Uuid::parse_str("80000000-0000-0000-0000-000000000004").unwrap();
    let eng_north_id = Uuid::parse_str("80000000-0000-0000-0000-000000000005").unwrap();
    let eng_south_id = Uuid::parse_str("80000000-0000-0000-0000-000000000006").unwrap();
    let eng_east_id = Uuid::parse_str("80000000-0000-0000-0000-000000000007").unwrap();

    // Syrex Hierarchy Organizations
    let syrex_corp_id = Uuid::parse_str("90000000-0000-0000-0000-000000000001").unwrap();
    let north_region_id = Uuid::parse_str("90000000-0000-0000-0000-000000000002").unwrap();
    let south_region_id = Uuid::parse_str("90000000-0000-0000-0000-000000000003").unwrap();
    let east_region_id = Uuid::parse_str("90000000-0000-0000-0000-000000000004").unwrap();

    // ==========================================
    // Helper functions
    // ==========================================
    async fn insert_user(
        pool: &sqlx::PgPool,
        id: Uuid,
        email: &str,
        name: &str,
        phone: &str,
        hash: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO users (id, email, password_hash, name, phone, status, created_at)
            VALUES ($1, $2, $3, $4, $5, 'active', NOW())
            ON CONFLICT (id) DO UPDATE SET email = $2, password_hash = $3, name = $4, phone = $5, status = 'active'
            "#,
            id, email, hash, name, phone
        ).execute(pool).await?;
        Ok(())
    }

    async fn assign(
        pool: &sqlx::PgPool,
        uid: Uuid,
        rid: Uuid,
        oid: Uuid,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO user_role_assignments (user_id, role_id, org_id) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            uid, rid, oid
        ).execute(pool).await?;
        sqlx::query!(
            "INSERT INTO user_org_assignments (user_id, org_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            uid, oid
        ).execute(pool).await?;
        Ok(())
    }

    // ==========================================
    // 0. Cleanup (comprehensive)
    // ==========================================
    println!("Cleaning up old data...");

    // Break FK: organizations.manager_id -> users
    sqlx::query!("UPDATE organizations SET manager_id = NULL WHERE manager_id IS NOT NULL")
        .execute(&pool)
        .await?;

    // Delete dependent data
    sqlx::query!("DELETE FROM inventory_ledger WHERE asset_id IN (SELECT id FROM assets WHERE serial_number LIKE 'TEST-%')").execute(&pool).await?;
    sqlx::query!("DELETE FROM warranties WHERE asset_id IN (SELECT id FROM assets WHERE serial_number LIKE 'TEST-%')").execute(&pool).await?;
    sqlx::query!("DELETE FROM complaints WHERE asset_id IN (SELECT id FROM assets WHERE serial_number LIKE 'TEST-%')").execute(&pool).await?;
    sqlx::query!("DELETE FROM assets WHERE serial_number LIKE 'TEST-%'")
        .execute(&pool)
        .await?;
    sqlx::query!("DELETE FROM products WHERE name LIKE 'Test %'")
        .execute(&pool)
        .await?;
    sqlx::query!("DELETE FROM outlets WHERE name LIKE 'Test %'")
        .execute(&pool)
        .await?;

    // Clean workflow/audit/attachments for test + syrex users
    sqlx::query!("DELETE FROM workflow_instance_history WHERE actor_id IN (SELECT id FROM users WHERE phone LIKE '91%' AND (phone LIKE '9198765%' OR phone LIKE '910000%'))").execute(&pool).await?;
    sqlx::query!("DELETE FROM audit_logs WHERE user_id IN (SELECT id FROM users WHERE phone LIKE '91%' AND (phone LIKE '9198765%' OR phone LIKE '910000%'))").execute(&pool).await?;
    sqlx::query!("DELETE FROM attachments WHERE uploaded_by IN (SELECT id FROM users WHERE phone LIKE '91%' AND (phone LIKE '9198765%' OR phone LIKE '910000%'))").execute(&pool).await?;

    // Clean role/org assignments for all known user IDs
    sqlx::query!(
        "DELETE FROM user_role_assignments WHERE user_id IN ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
        test_admin_id,
        test_manager_id,
        test_staff_id,
        syrex_admin_id,
        mgr_north_id,
        mgr_south_id,
        mgr_east_id,
        eng_north_id,
        eng_south_id,
        eng_east_id
    )
    .execute(&pool)
    .await?;
    sqlx::query!(
        "DELETE FROM user_org_assignments WHERE user_id IN ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
        test_admin_id,
        test_manager_id,
        test_staff_id,
        syrex_admin_id,
        mgr_north_id,
        mgr_south_id,
        mgr_east_id,
        eng_north_id,
        eng_south_id,
        eng_east_id
    )
    .execute(&pool)
    .await?;

    // Delete organizations by ID
    sqlx::query!(
        "DELETE FROM organizations WHERE id IN ($1,$2,$3,$4,$5,$6,$7)",
        test_company_id,
        test_region_id,
        test_outlet_org_id,
        syrex_corp_id,
        north_region_id,
        south_region_id,
        east_region_id
    )
    .execute(&pool)
    .await?;
    // Also by name pattern
    sqlx::query!("DELETE FROM organizations WHERE name LIKE 'Test %' OR name = 'Hierarchy Test Corp' OR name = 'Syrex Corp' OR name LIKE '%Region'")
        .execute(&pool).await?;

    // Delete users by ID
    sqlx::query!(
        "DELETE FROM users WHERE id IN ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
        test_admin_id,
        test_manager_id,
        test_staff_id,
        syrex_admin_id,
        mgr_north_id,
        mgr_south_id,
        mgr_east_id,
        eng_north_id,
        eng_south_id,
        eng_east_id
    )
    .execute(&pool)
    .await?;
    // Also by phone pattern
    sqlx::query!("DELETE FROM users WHERE phone LIKE '9198765%' OR phone LIKE '910000000%'")
        .execute(&pool)
        .await?;
    // Also delete admin@syrex.com if it exists from a previous seed
    sqlx::query!("DELETE FROM users WHERE email = 'admin@syrex.com'")
        .execute(&pool)
        .await?;

    println!("Cleanup complete.");

    // ==========================================
    // 1. Create Test Users
    // ==========================================
    println!("Creating Test Users...");

    insert_user(
        &pool,
        test_admin_id,
        "test.admin@example.com",
        "Test Admin User",
        "919876543210",
        password_hash,
    )
    .await?;
    insert_user(
        &pool,
        test_manager_id,
        "test.manager@example.com",
        "Test Manager User",
        "919876543211",
        password_hash,
    )
    .await?;
    insert_user(
        &pool,
        test_staff_id,
        "test.staff@example.com",
        "Test Staff User",
        "919876543212",
        password_hash,
    )
    .await?;

    // ==========================================
    // 2. Create Syrex Hierarchy Users
    // ==========================================
    println!("Creating Syrex Hierarchy Users...");

    insert_user(
        &pool,
        syrex_admin_id,
        "admin@syrex.com",
        "Syrex Admin",
        "910000000001",
        password_hash,
    )
    .await?;
    insert_user(
        &pool,
        mgr_north_id,
        "manager.north@syrex.com",
        "North Regional Manager",
        "910000000002",
        password_hash,
    )
    .await?;
    insert_user(
        &pool,
        mgr_south_id,
        "manager.south@syrex.com",
        "South Regional Manager",
        "910000000003",
        password_hash,
    )
    .await?;
    insert_user(
        &pool,
        mgr_east_id,
        "manager.east@syrex.com",
        "East Regional Manager",
        "910000000004",
        password_hash,
    )
    .await?;
    insert_user(
        &pool,
        eng_north_id,
        "engineer.north@syrex.com",
        "North Service Engineer",
        "910000000005",
        password_hash,
    )
    .await?;
    insert_user(
        &pool,
        eng_south_id,
        "engineer.south@syrex.com",
        "South Service Engineer",
        "910000000006",
        password_hash,
    )
    .await?;
    insert_user(
        &pool,
        eng_east_id,
        "engineer.east@syrex.com",
        "East Service Engineer",
        "910000000007",
        password_hash,
    )
    .await?;

    // ==========================================
    // 3. Create Organizations
    // ==========================================
    println!("Creating Organizations...");

    // Test orgs (flat)
    sqlx::query!(
        "INSERT INTO organizations (id, name, type, created_at, updated_at) VALUES ($1, $2, $3, NOW(), NOW()) ON CONFLICT (id) DO NOTHING",
        test_company_id, "Test Company", "branch"
    ).execute(&pool).await?;
    sqlx::query!(
        "INSERT INTO organizations (id, name, type, created_at, updated_at) VALUES ($1, $2, $3, NOW(), NOW()) ON CONFLICT (id) DO NOTHING",
        test_region_id, "Test Region", "region"
    ).execute(&pool).await?;
    sqlx::query!(
        "INSERT INTO organizations (id, name, type, created_at, updated_at) VALUES ($1, $2, $3, NOW(), NOW()) ON CONFLICT (id) DO NOTHING",
        test_outlet_org_id, "Test Outlet Org", "outlet"
    ).execute(&pool).await?;

    // Syrex hierarchy (with parent_id)
    sqlx::query!(
        "INSERT INTO organizations (id, name, type, manager_id, created_at, updated_at) VALUES ($1, $2, 'company', $3, NOW(), NOW()) ON CONFLICT (id) DO NOTHING",
        syrex_corp_id, "Syrex Corp", syrex_admin_id
    ).execute(&pool).await?;
    sqlx::query!(
        "INSERT INTO organizations (id, name, type, parent_id, manager_id, created_at, updated_at) VALUES ($1, $2, 'region', $3, $4, NOW(), NOW()) ON CONFLICT (id) DO NOTHING",
        north_region_id, "North Region", syrex_corp_id, mgr_north_id
    ).execute(&pool).await?;
    sqlx::query!(
        "INSERT INTO organizations (id, name, type, parent_id, manager_id, created_at, updated_at) VALUES ($1, $2, 'region', $3, $4, NOW(), NOW()) ON CONFLICT (id) DO NOTHING",
        south_region_id, "South Region", syrex_corp_id, mgr_south_id
    ).execute(&pool).await?;
    sqlx::query!(
        "INSERT INTO organizations (id, name, type, parent_id, manager_id, created_at, updated_at) VALUES ($1, $2, 'region', $3, $4, NOW(), NOW()) ON CONFLICT (id) DO NOTHING",
        east_region_id, "East Region", syrex_corp_id, mgr_east_id
    ).execute(&pool).await?;

    // ==========================================
    // 4. Create Outlets
    // ==========================================
    println!("Creating Outlets...");

    async fn insert_outlet(
        pool: &sqlx::PgPool,
        id: Uuid,
        name: &str,
        r#type: &str,
        phone: &str,
        org_id: Uuid,
        city: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO outlets (id, name, outlet_type, phone, org_id, address, city, state, pincode, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, 'Test Address', $6, 'State', '000000', NOW(), NOW())
            ON CONFLICT (id) DO NOTHING
            "#,
            id, name, r#type, phone, org_id, city
        ).execute(pool).await?;
        Ok(())
    }

    insert_outlet(
        &pool,
        outlet1_id,
        "Test Main Outlet",
        "exclusive_store",
        "919876543220",
        test_company_id,
        "Mumbai",
    )
    .await?;
    insert_outlet(
        &pool,
        outlet2_id,
        "Test Service Center",
        "dealer",
        "919876543221",
        test_region_id,
        "Pune",
    )
    .await?;
    insert_outlet(
        &pool,
        outlet3_id,
        "Test Warehouse",
        "distributor",
        "919876543222",
        test_company_id,
        "Bangalore",
    )
    .await?;

    // ==========================================
    // 5. Create Products
    // ==========================================
    println!("Creating Products...");

    async fn insert_product(
        pool: &sqlx::PgPool,
        id: Uuid,
        name: &str,
        cat: &str,
        price: f64,
    ) -> Result<(), sqlx::Error> {
        let price_dec = Decimal::from_f64(price).unwrap_or_default();
        sqlx::query!(
            r#"
            INSERT INTO products (id, name, category, brand_name, description, base_price, warranty_months, created_at, updated_at)
            VALUES ($1, $2, $3, 'TestBrand', 'Test Description', $4, 24, NOW(), NOW())
            ON CONFLICT (id) DO NOTHING
            "#,
            id, name, cat, price_dec
        ).execute(pool).await?;
        Ok(())
    }

    insert_product(
        &pool,
        prod1_id,
        "Test Tubular Battery",
        "tall_tubular_battery",
        12000.00,
    )
    .await?;
    insert_product(
        &pool,
        prod2_id,
        "Test Automotive Battery",
        "automotive_battery",
        5000.00,
    )
    .await?;

    // ==========================================
    // 6. Create Assets
    // ==========================================
    println!("Creating Assets...");

    async fn insert_asset(
        pool: &sqlx::PgPool,
        id: Uuid,
        prod_id: Uuid,
        sn: &str,
        outlet_id: Option<Uuid>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO assets (id, product_id, serial_number, status, condition, current_outlet_id, created_at, updated_at)
            VALUES ($1, $2, $3, 'in_stock', 'new', $4, NOW(), NOW())
            ON CONFLICT (id) DO NOTHING
            "#,
            id, prod_id, sn, outlet_id
        ).execute(pool).await?;
        Ok(())
    }

    insert_asset(&pool, asset1_id, prod1_id, "TEST-REF-001", Some(outlet1_id)).await?;
    insert_asset(&pool, asset2_id, prod1_id, "TEST-REF-002", Some(outlet1_id)).await?;

    // ==========================================
    // 7. Assign Roles & Permissions
    // ==========================================
    println!("Assigning Roles & Permissions...");

    let admin_role = sqlx::query!("SELECT id FROM roles WHERE name = 'Admin'")
        .fetch_one(&pool)
        .await?;
    let manager_role = sqlx::query!("SELECT id FROM roles WHERE name = 'Manager'")
        .fetch_one(&pool)
        .await?;
    let staff_role = sqlx::query!("SELECT id FROM roles WHERE name = 'Staff'")
        .fetch_one(&pool)
        .await?;

    // Test users -> Test orgs
    assign(&pool, test_admin_id, admin_role.id, test_company_id).await?;
    assign(&pool, test_manager_id, manager_role.id, test_region_id).await?;
    assign(&pool, test_staff_id, staff_role.id, test_outlet_org_id).await?;

    // Syrex Admin -> Syrex Corp (Admin)
    assign(&pool, syrex_admin_id, admin_role.id, syrex_corp_id).await?;

    // Regional Managers -> their regions
    assign(&pool, mgr_north_id, manager_role.id, north_region_id).await?;
    assign(&pool, mgr_south_id, manager_role.id, south_region_id).await?;
    assign(&pool, mgr_east_id, manager_role.id, east_region_id).await?;

    // Service Engineers (Staff role) -> their regions
    assign(&pool, eng_north_id, staff_role.id, north_region_id).await?;
    assign(&pool, eng_south_id, staff_role.id, south_region_id).await?;
    assign(&pool, eng_east_id, staff_role.id, east_region_id).await?;

    // ==========================================
    // Done!
    // ==========================================
    println!("\n✅ Seed complete!");
    println!("=========================================");
    println!("Test Users:");
    println!("  - test.admin@example.com    / password123 (Admin @ Test Company)");
    println!("  - test.manager@example.com  / password123 (Manager @ Test Region)");
    println!("  - test.staff@example.com    / password123 (Staff @ Test Outlet Org)");
    println!("=========================================");
    println!("Syrex Hierarchy:");
    println!("  Syrex Corp (Company)");
    println!("    Admin: admin@syrex.com / password123");
    println!("    ├── North Region");
    println!("    │   Manager: manager.north@syrex.com / password123");
    println!("    │   Engineer: engineer.north@syrex.com / password123");
    println!("    ├── South Region");
    println!("    │   Manager: manager.south@syrex.com / password123");
    println!("    │   Engineer: engineer.south@syrex.com / password123");
    println!("    └── East Region");
    println!("        Manager: manager.east@syrex.com / password123");
    println!("        Engineer: engineer.east@syrex.com / password123");
    println!("=========================================");
    println!("Test Data:");
    println!("  - Outlets: Test Main Outlet, Test Service Center, Test Warehouse");
    println!("  - Products: Test Tubular Battery, Test Automotive Battery");
    println!("  - Assets: TEST-REF-001, TEST-REF-002");

    Ok(())
}
