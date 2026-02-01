use thiserror::Error;

#[derive(Debug, Error)]
pub enum InventoryError {
    #[error("Invalid asset state: {0}")]
    InvalidState(String),

    #[error("Asset not found")]
    NotFound,

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl From<InventoryError> for crate::auth::errors::AuthError {
    fn from(err: InventoryError) -> Self {
        match err {
            InventoryError::InvalidState(msg) => {
                crate::auth::errors::AuthError::DatabaseError(sqlx::Error::Decode(msg.into()))
            }
            InventoryError::NotFound => {
                crate::auth::errors::AuthError::DatabaseError(sqlx::Error::RowNotFound)
            }
            InventoryError::Database(e) => crate::auth::errors::AuthError::DatabaseError(e),
        }
    }
}
