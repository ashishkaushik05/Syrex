use thiserror::Error;

#[derive(Debug, Error)]
pub enum OutletError {
    #[error("Outlet not found")]
    NotFound,

    #[error("Invalid data: {0}")]
    InvalidData(String),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

// Convert to AuthError for API layer
impl From<OutletError> for crate::auth::errors::AuthError {
    fn from(err: OutletError) -> Self {
        match err {
            OutletError::NotFound => {
                crate::auth::errors::AuthError::DatabaseError(sqlx::Error::RowNotFound)
            }
            OutletError::InvalidData(_) => crate::auth::errors::AuthError::InvalidCredentials,
            OutletError::Database(e) => crate::auth::errors::AuthError::DatabaseError(e),
        }
    }
}
