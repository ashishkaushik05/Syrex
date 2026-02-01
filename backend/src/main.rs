use actix_web::{App, HttpServer, web};
use tracing::info;

mod api;
mod auth; // Internal auth module
mod config;
mod db;
mod observability;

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
    let pool_clone = pool.clone();
    tokio::spawn(async move {
        if let Err(e) = auth::service::cleanup_sessions(&pool_clone).await {
            tracing::error!("Failed to cleanup sessions: {:?}", e);
        }
    });

    // 4. Start Server
    let address = format!("{}:{}", settings.server.host, settings.server.port);
    info!("Starting server at {}", address);

    let pool_data = web::Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .app_data(pool_data.clone())
            .configure(api::configure)
    })
    .bind(&address)?
    .run()
    .await?;

    Ok(())
}
