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
}

impl actix_web::ResponseError for WarrantyError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            WarrantyError::NotFound => actix_web::http::StatusCode::NOT_FOUND,
            WarrantyError::AssetValidation(_) => actix_web::http::StatusCode::BAD_REQUEST,
            WarrantyError::Workflow(e) => e.status_code(),
            _ => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
