use actix_web::web;
use sqlx::PgPool;
use tracing::info;

pub mod analytics;
pub mod api;
pub mod attachment;
pub mod audit;
pub mod auth;
pub mod business;
pub mod catalog;
pub mod common;
pub mod complaint;
pub mod config;
pub mod db;
pub mod iam;
pub mod inventory;
pub mod middleware;
pub mod observability;
pub mod org;
pub mod outlet;
pub mod reporting;
pub mod storage;
pub mod warranty;
pub mod workflow;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    // 0. Load .env
    dotenvy::dotenv().ok();

    // 1. Load configuration
    let settings = config::Settings::new()?;

    // 2. Setup Logging
    observability::init(&settings)?;

    // 3. Initialize Database
    info!("Initializing database connection pool...");
    let pool = db::init_pool(&settings.database).await?;
    info!("Database connection pipeline established.");

    // 3.1 Cleanup expired sessions (Phase 5)
    if let Err(e) = auth::service::cleanup_sessions(&pool).await {
        tracing::warn!("Failed to cleanup sessions on startup: {:?}", e);
    }

    // 3.2 Initialize Storage Service
    info!("Initializing storage service...");
    let storage = storage::StorageService::new(&settings.storage).await;
    info!("Storage service initialized.");

    // 3.3 Initialize MinIO Client
    info!("Initializing MinIO client...");
    let minio = storage::MinioClient::new(
        settings.storage.endpoint_url.clone(),
        settings.storage.access_key_id.clone(),
        settings.storage.secret_access_key.to_string(),
        settings.storage.bucket_name.clone(),
    )
    .await?;
    info!("MinIO client initialized.");

    // 4. Start Server
    let address = format!("{}:{}", settings.server.host, settings.server.port);
    info!("Starting server at {}", address);

    let pool_data = web::Data::new(pool);
    let storage_data = web::Data::new(storage);
    let minio_data = web::Data::new(minio);

    actix_web::HttpServer::new(move || {
        let cors = actix_cors::Cors::default()
            .allowed_origin("http://localhost:5173")
            .allowed_origin("http://localhost:5174")
            .allowed_origin("http://localhost:5175")
            .allowed_origin("http://127.0.0.1:5173")
            .allow_any_method()
            .allow_any_header()
            .supports_credentials()
            .max_age(3600);

        actix_web::App::new()
            // Phase 20: Production Safety Middleware
            .wrap(middleware::SecurityHeaders)
            .wrap(middleware::RequestId)
            .wrap(middleware::RequestLogger)
            .wrap(middleware::RateLimiter::new())
            .wrap(middleware::RequestTimeout::default())
            .wrap(cors) // CORS must be outer-most to handle all responses
            // Application data
            .app_data(pool_data.clone())
            .app_data(storage_data.clone())
            .app_data(minio_data.clone())
            // API routes
            .configure(api::configure)
    })
    .bind(&address)?
    .run()
    .await?;

    Ok(())
}

// Helper for integration tests to get the App factory configuration
// This is not perfect as HttpServer expects a factory, but for functional testing of handlers we might need `test::init_service`.
// However, `tests/` run against a real running server or need to construct one.
// The standard Actix integration test approach is `test::init_service(App::new()...)`
// We should expose a function that configures the `App` so tests can use it.

pub fn configure_app(
    cfg: &mut web::ServiceConfig,
    pool: PgPool,
    storage: storage::StorageService,
    minio: storage::MinioClient,
) {
    let pool_data = web::Data::new(pool);
    let storage_data = web::Data::new(storage);
    let minio_data = web::Data::new(minio);

    cfg.app_data(pool_data)
        .app_data(storage_data)
        .app_data(minio_data)
        .configure(api::configure);
}
