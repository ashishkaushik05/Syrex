use config::{Config, ConfigError, Environment};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub server: ServerSettings,
    pub database: DatabaseSettings,
    pub storage: StorageSettings,
    pub log_level: String,
}

#[derive(Debug, Deserialize)]
pub struct ServerSettings {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize)]
pub struct DatabaseSettings {
    pub username: String,
    pub password: Secret<String>,
    pub port: u16,
    pub host: String,
    pub database_name: String,
    pub require_ssl: bool,
    pub max_connections: u32,
}

#[derive(Debug, Deserialize)]
pub struct StorageSettings {
    pub endpoint_url: String,
    pub region: String,
    pub bucket_name: String,
    pub access_key_id: String,
    pub secret_access_key: Secret<String>,
}

#[derive(Debug, Deserialize)]
pub struct Secret<T>(T);

impl<T: std::fmt::Display> std::fmt::Display for Secret<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "*****")
    }
}

impl<T> std::ops::Deref for Secret<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let builder = Config::builder()
            // Server defaults
            .set_default("server.host", "127.0.0.1")?
            .set_default("server.port", 8080)?
            .set_default("log_level", "info")?
            // Database defaults
            .set_default("database.max_connections", 5)?
            .set_default("database.require_ssl", false)?
            .set_default("database.username", "syrex")?
            .set_default("database.password", "syrex")?
            .set_default("database.host", "127.0.0.1")?
            .set_default("database.port", 5432)?
            .set_default("database.database_name", "syrex")?
            // Storage defaults (MinIO local)
            .set_default("storage.endpoint_url", "http://127.0.0.1:9000")?
            .set_default("storage.region", "us-east-1")?
            .set_default("storage.bucket_name", "syrex-assets")?
            .set_default("storage.access_key_id", "syrex")?
            .set_default("storage.secret_access_key", "syrexpassword")?
            // Merge environment variables
            .add_source(Environment::with_prefix("SYREX").separator("__"));

        let config = builder.build()?;
        config.try_deserialize()
    }
}
