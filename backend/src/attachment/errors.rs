use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use std::fmt;

#[derive(Debug)]
pub enum AttachmentError {
    NotFound(String),
    Database(sqlx::Error),
    Storage(String),
    Unauthorized,
}

impl fmt::Display for AttachmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(msg) => write!(f, "Attachment not found: {}", msg),
            Self::Database(e) => write!(f, "Database error: {}", e),
            Self::Storage(msg) => write!(f, "Storage error: {}", msg),
            Self::Unauthorized => write!(f, "Unauthorized access"),
        }
    }
}

impl std::error::Error for AttachmentError {}

impl ResponseError for AttachmentError {
    fn error_response(&self) -> HttpResponse {
        match self {
            Self::NotFound(_) => HttpResponse::NotFound().json(serde_json::json!({
                "error": self.to_string()
            })),
            Self::Database(_) => HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Internal server error"
            })),
            Self::Storage(_) => HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Storage error"
            })),
            Self::Unauthorized => HttpResponse::Forbidden().json(serde_json::json!({
                "error": "Unauthorized"
            })),
        }
    }

    fn status_code(&self) -> StatusCode {
        match self {
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Unauthorized => StatusCode::FORBIDDEN,
        }
    }
}

impl From<sqlx::Error> for AttachmentError {
    fn from(e: sqlx::Error) -> Self {
        Self::Database(e)
    }
}
