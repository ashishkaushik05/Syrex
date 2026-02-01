use actix_web::{App, HttpServer, web};
use tracing::info;

mod api;
pub mod attachment;
pub mod audit;
mod auth; // Internal auth module
pub mod business;
pub mod catalog;
pub mod common;
pub mod complaint;
mod config;
mod db;
pub mod iam;
pub mod inventory;
pub mod middleware;
mod observability;
pub mod org;
pub mod outlet;
pub mod reporting;
pub mod storage;
pub mod warranty;
pub mod workflow;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    if let Err(e) = run().await {
        eprintln!("Fatal error: {e}");
        std::process::exit(1);
    }
    Ok(())
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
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

    HttpServer::new(move || {
        App::new()
            // Phase 20: Production Safety Middleware
            .wrap(middleware::SecurityHeaders)
            .wrap(middleware::RequestId)
            .wrap(middleware::RequestLogger)
            .wrap(middleware::RateLimiter::new())
            .wrap(middleware::RequestTimeout::default())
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
