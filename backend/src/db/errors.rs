use thiserror::Error;

#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum DatabaseError {
    #[error("Failed to connect to database")]
    ConnectionFailed(#[from] sqlx::Error),

    #[error("Migration failed: {0}")]
    MigrationFailed(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),
}
