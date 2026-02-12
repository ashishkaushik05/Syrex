use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AnalyticsError {
    #[error("Database error: {0}")]
    DatabaseError(sqlx::Error),
    #[error("Invalid range: {0}")]
    InvalidRange(String),
}

impl ResponseError for AnalyticsError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AnalyticsError::DatabaseError(_) => {
                HttpResponse::InternalServerError().json("Internal Server Error")
            }
            AnalyticsError::InvalidRange(msg) => HttpResponse::BadRequest().json(msg),
        }
    }
}
