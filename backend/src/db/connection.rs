use super::errors::DatabaseError;
use crate::config::DatabaseSettings;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use sqlx::{ConnectOptions, PgPool};
use std::time::Duration;
use tracing::log::LevelFilter;

/// Initialize the database connection pool.
/// Verifies connection by running a simple query.
pub async fn init_pool(settings: &DatabaseSettings) -> Result<PgPool, DatabaseError> {
    let ssl_mode = if settings.require_ssl {
        PgSslMode::Require
    } else {
        PgSslMode::Disable
    };

    let connect_options = PgConnectOptions::new()
        .host(&settings.host)
        .port(settings.port)
        .username(&settings.username)
        .password(&settings.password)
        .database(&settings.database_name)
        .ssl_mode(ssl_mode)
        .log_statements(LevelFilter::Info);

    let pool = PgPoolOptions::new()
        .max_connections(settings.max_connections)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(connect_options)
        .await
        .map_err(DatabaseError::ConnectionFailed)?;

    // Verify connection
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .map_err(DatabaseError::ConnectionFailed)?;

    Ok(pool)
}
