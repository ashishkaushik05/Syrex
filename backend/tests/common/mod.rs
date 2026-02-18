use actix_web::{App, test};
use backend::config::Settings;
use backend::storage::{MinioClient, StorageService};
use sqlx::PgPool;

pub struct TestApp {
    #[allow(dead_code)]
    pub address: String,
    pub db_pool: PgPool,
    #[allow(dead_code)]
    pub storage: StorageService,
    // We can also hold a client if we spawn the server
}

pub async fn spawn_app() -> TestApp {
    dotenvy::dotenv().ok();
    let settings = Settings::new().expect("Failed to load settings");

    // Initialize dependencies
    let db_pool = backend::db::init_pool(&settings.database)
        .await
        .expect("Failed to init DB");

    let storage = StorageService::new(&settings.storage).await;

    // MinIO
    let minio = MinioClient::new(
        settings.storage.endpoint_url.clone(),
        settings.storage.access_key_id.clone(),
        settings.storage.secret_access_key.to_string(),
        settings.storage.bucket_name.clone(),
    )
    .await
    .expect("Failed to create minio client");

    // Run migrations to ensure test DB schema is up to date
    sqlx::migrate!("./migrations")
        .run(&db_pool)
        .await
        .expect("Failed to migrate database");

    // Bind listener
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    let port = listener.local_addr().unwrap().port();
    let address = format!("http://127.0.0.1:{}", port);

    let pool_clone = db_pool.clone();
    let storage_clone = storage.clone();
    let minio_clone = minio.clone();

    let server = actix_web::HttpServer::new(move || {
        actix_web::App::new().configure(|cfg| {
            backend::configure_app(
                cfg,
                pool_clone.clone(),
                storage_clone.clone(),
                minio_clone.clone(),
            )
        })
    })
    .shutdown_timeout(1)
    .listen(listener)
    .expect("Failed to bind listener")
    .run();

    tokio::spawn(server);

    TestApp {
        address,
        db_pool,
        storage,
    }
}

#[allow(dead_code)]
pub async fn create_test_service(
    app: &TestApp,
) -> impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
> {
    // Re-create MinioClient here since it's not Clone-able easily or just create new
    let settings = Settings::new().expect("Failed to load settings");
    let minio = MinioClient::new(
        settings.storage.endpoint_url.clone(),
        settings.storage.access_key_id.clone(),
        settings.storage.secret_access_key.to_string(),
        settings.storage.bucket_name.clone(),
    )
    .await
    .unwrap_or_else(|_| panic!("MinIO required for tests")); // Or handle gracefully

    let pool = app.db_pool.clone();
    let storage = app.storage.clone();

    test::init_service(App::new().configure(|cfg| {
        backend::configure_app(cfg, pool, storage, minio);
    }))
    .await
}

#[allow(dead_code)]
pub async fn create_authed_user(
    app: &TestApp,
    role: backend::business::metadata::UserRole,
) -> (String, backend::auth::models::User) {
    use uuid::Uuid;

    // 1. Create User
    let phone = format!(
        "+91{}",
        9000000000u64 + (Uuid::new_v4().as_u128() % 100000) as u64
    );
    let password = "password123";
    let hash = argon2::password_hash::PasswordHash::generate(
        argon2::Argon2::default(),
        password,
        &argon2::password_hash::SaltString::generate(&mut rand::thread_rng()),
    )
    .unwrap()
    .to_string();

    let user_id = Uuid::new_v4();
    let rec = sqlx::query!(
        r#"
        INSERT INTO users (id, phone, password_hash, status)
        VALUES ($1, $2, $3, 'active')
        RETURNING id, phone, status, created_at
        "#,
        user_id,
        phone,
        hash
    )
    .fetch_one(&app.db_pool)
    .await
    .expect("Failed to create user");

    let user = backend::auth::models::User {
        id: rec.id,
        phone: rec.phone,
        name: None,
        email: None,
        avatar_url: None,
        status: rec.status,
        created_at: rec.created_at,
    };

    // 2. Create Role (if not exists) & Assign
    let _role_name = format!("{:?}", role); // Assuming Debug gives the name, or use to_string() if Display implemented
    // Ideally we should use the string representation expected by the DB.
    // Let's assume UserRole derives Debug/Display appropriately or use serde to serialize it.
    let role_name_str = serde_json::to_string(&role).unwrap().replace("\"", "");

    // First try to get existing role, or create new one
    let role_id: Uuid = sqlx::query_scalar!(
        "INSERT INTO roles (id, name) VALUES ($1, $2) ON CONFLICT (name) DO UPDATE SET name=EXCLUDED.name RETURNING id",
        Uuid::new_v4(),
        role_name_str
    )
    .fetch_one(&app.db_pool)
    .await
    .unwrap();

    // Assign permissions to the role if it's Admin
    // For Admin, we want all permissions
    if matches!(role, backend::business::metadata::UserRole::Admin) {
        // First, ensure core permissions exist (in case migrations haven't seeded them properly)
        let core_permissions = vec![
            ("assets:read", "View assets"),
            ("assets:write", "Create and update assets"),
            ("assets:delete", "Delete assets"),
            ("org:view", "View organization details"),
            ("org:manage", "Manage organization settings"),
            ("iam:view", "View IAM roles and permissions"),
            ("iam:manage", "Manage IAM roles and assignments"),
            ("catalog:read", "View product catalog"),
            ("catalog:write", "Manage product catalog"),
            ("outlet:read", "View outlets"),
            ("outlet:write", "Manage outlets"),
            ("complaint:read", "View complaints"),
            ("complaint:write", "Manage complaints"),
            ("warranty:read", "View warranties"),
            ("warranty:write", "Manage warranties"),
        ];

        for (key, desc) in core_permissions {
            sqlx::query!(
                "INSERT INTO permissions (id, key, description) VALUES ($1, $2, $3) ON CONFLICT (key) DO NOTHING",
                Uuid::new_v4(),
                key,
                desc
            )
            .execute(&app.db_pool)
            .await
            .unwrap();
        }

        // Now assign all permissions to the Admin role
        let assigned = sqlx::query!(
            "INSERT INTO role_permissions (role_id, permission_id)
             SELECT $1, id FROM permissions
             ON CONFLICT DO NOTHING
             RETURNING role_id",
            role_id
        )
        .fetch_all(&app.db_pool)
        .await
        .unwrap();

        eprintln!("Assigned {} permissions to Admin role", assigned.len());
    }

    // 3. Assign Role to User (Org is optional, but robust apps often require it)
    let org_id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO organizations (id, name, type) VALUES ($1, $2, 'outlet')",
        org_id,
        "Auth Org"
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    sqlx::query!(
        "INSERT INTO user_role_assignments (user_id, role_id, org_id) VALUES ($1, $2, $3)",
        user_id,
        role_id,
        org_id
    )
    .execute(&app.db_pool)
    .await
    .unwrap();

    // 4. Login to get token
    // 4. Login to get token

    // We can't easily call the service::login here without duplicating logic or making service public.
    // Instead, let's just generate a token using `auth::service::create_session` logic simulation or by calling the endpoint.
    // But calling endpoint requires `service` which we don't have here.
    // We'll create a session manually in DB and sign a token?
    // Or just start a service temporarily?
    // Easiest is to use the `app` struct if we had the service factory, but `create_test_service` consumes valid app.

    // Actually, `backend::auth::service::login` is public. We can use that.
    let session = backend::auth::service::login(&app.db_pool, Some(phone.clone()), None, password)
        .await
        .expect("Login failed");

    (session.id.to_string(), user)
}
