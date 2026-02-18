use sqlx::postgres::PgPoolOptions;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env if available
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    println!("Connecting to DB...");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("Connected. Cleaning up companies...");

    // Delete 'Company' (PascalCase)
    let rows = sqlx::query!("DELETE FROM organizations WHERE type = 'Company'")
        .execute(&pool)
        .await?;
    println!(
        "Deleted {} organizations with type='Company'",
        rows.rows_affected()
    );

    // Delete 'company' (snake_case)
    let rows = sqlx::query!("DELETE FROM organizations WHERE type = 'company'")
        .execute(&pool)
        .await?;
    println!(
        "Deleted {} organizations with type='company'",
        rows.rows_affected()
    );

    Ok(())
}
