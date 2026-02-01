use actix_web::{HttpResponse, ResponseError};
use std::fmt;

#[derive(Debug)]
pub enum ReportError {
    Database(sqlx::Error),
    Unauthorized(String),
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReportError::Database(e) => write!(f, "Database error: {}", e),
            ReportError::Unauthorized(msg) => write!(f, "Unauthorized: {}", msg),
        }
    }
}

impl std::error::Error for ReportError {}

impl From<sqlx::Error> for ReportError {
    fn from(err: sqlx::Error) -> Self {
        ReportError::Database(err)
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
        }
    }
}
