use actix_web::{http::StatusCode, test};
use backend::business::metadata::UserRole;
use backend::outlet::models::Outlet;
use uuid::Uuid;

mod common;

#[actix_web::test]
async fn test_outlet_lifecycle_and_batch_ops() {
    let app = common::spawn_app().await;
    let service = common::create_test_service(&app).await;

    // 1. Create Outlet
    let _outlet_id = Uuid::new_v4();
    let org_id = Uuid::new_v4();

    // Setup Org
    let org_name = format!("Outlet Test Org {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO organizations (id, name, type) VALUES ($1, $2, 'outlet')",
        org_id,
        org_name
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    let phone1 = format!("9{}", (Uuid::new_v4().as_u128() % 1000000000));
    let create_req = serde_json::json!({
        "name": format!("Test Outlet {}", Uuid::new_v4()),
        "outlet_type": "dealer",
        "phone": format!("{:0<10}", phone1),
        "email": format!("test{}@example.com", Uuid::new_v4()),
        "address": "123 St",
        "city": "City",
        "state": "State",
        "pincode": "123456",
        "org_id": org_id
    });

    // Need Auth to hit endpoints.
    // Creating a user and getting token with 'outlets.write' permission.
    let (token, _) = common::create_authed_user(&app, UserRole::Admin).await;

    let req = test::TestRequest::post()
        .uri("/api/v1/outlets")
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&create_req)
        .to_request();
    let resp = test::call_service(&service, req).await;

    if !resp.status().is_success() {
        let status = resp.status();
        let headers = resp.headers().clone();
        let body = test::read_body(resp).await;
        println!(
            "Create Outlet Failed: Status: {}, Headers: {:?}, Body: {:?}",
            status, headers, body
        );
        panic!("Create Outlet failed: {}", status);
    }
    let outlet: Outlet = test::read_body_json(resp).await;
    // assert_eq!(outlet.name, "Test Outlet"); // Name is dynamic now

    // 2. Batch Update
    // Create another outlet manually for batch
    let outlet2_id = Uuid::new_v4();
    let phone2 = format!("8{}", (Uuid::new_v4().as_u128() % 1000000000));
    // Helper to insert outlet directly would be nice, but let's use API again or SQL
    // Using SQL for speed
    let outlet2_name = format!("Outlet 2 {}", Uuid::new_v4());
    sqlx::query!(
        "INSERT INTO outlets (id, name, outlet_type, phone, org_id) VALUES ($1, $2, $3, $4, $5)",
        outlet2_id,
        outlet2_name,
        "dealer",
        format!("{:0<10}", phone2),
        org_id
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    let batch_req = serde_json::json!({
        "outlet_ids": [outlet.id.0, outlet2_id], // Assuming OutletId wraps Uuid
        "updates": {
             "city": "New City"
        }
    });

    let req = test::TestRequest::patch()
        .uri("/api/v1/outlets/batch/update")
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&batch_req)
        .to_request();
    let resp = test::call_service(&service, req).await;
    assert_eq!(resp.status(), StatusCode::OK);

    // Verify Update
    let updated_outlets: Vec<Outlet> = test::read_body_json(resp).await;
    assert_eq!(updated_outlets.len(), 2);
    assert_eq!(updated_outlets[0].city.as_deref(), Some("New City"));
    assert_eq!(updated_outlets[1].city.as_deref(), Some("New City"));
}
