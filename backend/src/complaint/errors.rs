use crate::auth::errors::AuthError;

/// Complaint domain errors
#[derive(Debug, thiserror::Error)]
pub enum ComplaintError {
    #[error("Complaint not found")]
    NotFound,

    #[error("Invalid data: {0}")]
    InvalidData(String),

    #[error("Invalid state transition: {0}")]
    InvalidTransition(String),

    #[error("Asset not found or invalid")]
    AssetNotFound,

    #[error("Asset is scrapped and cannot have complaints")]
    AssetScrapped,

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Warranty already exists")]
    WarrantyAlreadyExists,

    #[error("Warranty expired on {0}")]
    WarrantyExpired(String),

    #[error("Invalid state: {0}")]
    InvalidState(String),

    #[error("Invalid request type: {0}")]
    InvalidRequestType(String),

    #[error("Asset not eligible: {0}")]
    AssetNotEligible(String),
}

/// Convert ComplaintError to AuthError for API layer
impl From<ComplaintError> for AuthError {
    fn from(err: ComplaintError) -> Self {
        match err {
            ComplaintError::NotFound => AuthError::NotFound,
            ComplaintError::InvalidData(msg) => AuthError::InvalidInput(msg),
            ComplaintError::InvalidTransition(msg) => AuthError::InvalidInput(msg),
            ComplaintError::AssetNotFound => AuthError::InvalidInput("Asset not found".to_string()),
            ComplaintError::AssetScrapped => {
                AuthError::InvalidInput("Asset is scrapped".to_string())
            }
            ComplaintError::Database(e) => AuthError::DatabaseError(e),
            ComplaintError::WarrantyAlreadyExists => {
                AuthError::InvalidInput("Warranty already exists".to_string())
            }
            ComplaintError::WarrantyExpired(date) => {
                AuthError::InvalidInput(format!("Warranty expired on {}", date))
            }
            ComplaintError::InvalidState(msg) => AuthError::InvalidInput(msg),
            ComplaintError::InvalidRequestType(msg) => AuthError::InvalidInput(msg),
            ComplaintError::AssetNotEligible(msg) => AuthError::InvalidInput(msg),
        }
    }
}
