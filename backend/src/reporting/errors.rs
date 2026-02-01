use actix_web::{HttpResponse, ResponseError};
use std::fmt;

#[derive(Debug)]
pub enum ReportError {
    Database(sqlx::Error),
    Unauthorized(String),
    Iam(crate::iam::errors::IamError),
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReportError::Database(e) => write!(f, "Database error: {}", e),
            ReportError::Unauthorized(msg) => write!(f, "Unauthorized: {}", msg),
            ReportError::Iam(e) => write!(f, "IAM error: {}", e),
        }
    }
}

impl std::error::Error for ReportError {}

impl From<sqlx::Error> for ReportError {
    fn from(err: sqlx::Error) -> Self {
        ReportError::Database(err)
    }
}

impl From<crate::iam::errors::IamError> for ReportError {
    fn from(err: crate::iam::errors::IamError) -> Self {
        ReportError::Iam(err)
    }
}

impl ResponseError for ReportError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ReportError::Database(_) => {
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Internal server error"
                }))
            }
            ReportError::Unauthorized(msg) => HttpResponse::Forbidden().json(serde_json::json!({
                "error": msg
            })),
            ReportError::Iam(e) => e.error_response(),
        }
    }
}
