use backend::config::Settings;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let settings = Settings::new().expect("Failed to load settings");

    let pool = backend::db::init_pool(&settings.database)
        .await
        .expect("Failed to connect to DB");

    println!("Running migrations...");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    println!("Migrations applied successfully!");
    Ok(())
}
