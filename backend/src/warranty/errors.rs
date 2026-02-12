use thiserror::Error;

#[derive(Error, Debug)]
pub enum WarrantyError {
    #[error("Warranty not found")]
    NotFound,
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Workflow error: {0}")]
    Workflow(#[from] crate::workflow::errors::WorkflowError),
    #[error("Asset validation failed: {0}")]
    AssetValidation(String),
    #[error("Invalid state: {0}")]
    InvalidState(String),
    #[error("Workflow definition not found")]
    WorkflowNotFound,
    #[error("Workflow state not found")]
    StateNotFound,
    #[error("Replacement asset not found")]
    ReplacementAssetNotFound,
    #[error("Replacement asset not available: {0}")]
    ReplacementAssetNotAvailable(String),
    #[error("Product mismatch: {0}")]
    ProductMismatch(String),
    #[error("Asset location mismatch: {0}")]
    AssetLocationMismatch(String),
    #[error("Warranty has expired")]
    WarrantyExpired,
}

impl actix_web::ResponseError for WarrantyError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            WarrantyError::NotFound => actix_web::http::StatusCode::NOT_FOUND,
            WarrantyError::AssetValidation(_) => actix_web::http::StatusCode::BAD_REQUEST,
            WarrantyError::Workflow(e) => e.status_code(),
            WarrantyError::InvalidState(_) => actix_web::http::StatusCode::BAD_REQUEST,
            WarrantyError::WorkflowNotFound => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            WarrantyError::StateNotFound => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            WarrantyError::ReplacementAssetNotFound => actix_web::http::StatusCode::NOT_FOUND,
            WarrantyError::ReplacementAssetNotAvailable(_) => {
                actix_web::http::StatusCode::BAD_REQUEST
            }
            WarrantyError::ProductMismatch(_) => actix_web::http::StatusCode::BAD_REQUEST,
            WarrantyError::AssetLocationMismatch(_) => actix_web::http::StatusCode::BAD_REQUEST,
            WarrantyError::WarrantyExpired => actix_web::http::StatusCode::BAD_REQUEST,
            _ => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
