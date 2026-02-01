use crate::auth::errors::AuthError;

/// Organization domain errors
#[derive(Debug, thiserror::Error)]
pub enum OrgError {
    #[error("Organization not found")]
    NotFound,

    #[error("Invalid data: {0}")]
    InvalidData(String),

    #[error("Parent organization not found")]
    ParentNotFound,

    #[error("Cycle detected: organization cannot be its own ancestor")]
    CycleDetected,

    #[error("User not found")]
    UserNotFound,

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Convert OrgError to AuthError for API layer
impl From<OrgError> for AuthError {
    fn from(err: OrgError) -> Self {
        match err {
            OrgError::NotFound => AuthError::Unauthorized,
            OrgError::InvalidData(msg) => AuthError::InvalidInput(msg),
            OrgError::ParentNotFound => {
                AuthError::InvalidInput("Parent organization not found".to_string())
            }
            OrgError::CycleDetected => {
                AuthError::InvalidInput("Cycle detected in organization hierarchy".to_string())
            }
            OrgError::UserNotFound => AuthError::InvalidInput("User not found".to_string()),
            OrgError::Database(e) => AuthError::DatabaseError(e),
        }
    }
}
