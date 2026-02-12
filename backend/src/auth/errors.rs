use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("User already exists")]
    UserAlreadyExists,

    #[error(transparent)]
    DatabaseError(#[from] sqlx::Error),

    #[error("Password hashing error")]
    HashError(String),

    #[error("Invalid session")]
    InvalidSession,

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Not found")]
    NotFound,

    #[error("Forbidden")]
    Forbidden,
}

impl ResponseError for AuthError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AuthError::InvalidCredentials => HttpResponse::Unauthorized()
                .json(serde_json::json!({"error": "Invalid credentials"})),
            AuthError::InvalidSession | AuthError::Unauthorized => {
                HttpResponse::Unauthorized().json(serde_json::json!({"error": "Unauthorized"}))
            }
            AuthError::UserAlreadyExists => {
                HttpResponse::Conflict().json(serde_json::json!({"error": "User already exists"}))
            }
            AuthError::InvalidInput(msg) => {
                HttpResponse::BadRequest().json(serde_json::json!({"error": msg}))
            }
            AuthError::NotFound => {
                HttpResponse::NotFound().json(serde_json::json!({"error": "Not found"}))
            }
            AuthError::Forbidden => {
                HttpResponse::Forbidden().json(serde_json::json!({"error": "Forbidden"}))
            }
            AuthError::DatabaseError(e) => {
                tracing::error!("Database error: {:?}", e);
                HttpResponse::InternalServerError()
                    .json(serde_json::json!({"error": "Internal server error"}))
            }
            AuthError::HashError(e) => {
                tracing::error!("Hash error: {:?}", e);
                HttpResponse::InternalServerError()
                    .json(serde_json::json!({"error": "Internal server error"}))
            }
        }
    }

    fn status_code(&self) -> StatusCode {
        match self {
            AuthError::InvalidCredentials | AuthError::InvalidSession | AuthError::Unauthorized => {
                StatusCode::UNAUTHORIZED
            }
            AuthError::UserAlreadyExists => StatusCode::CONFLICT,
            AuthError::InvalidInput(_) => StatusCode::BAD_REQUEST,
            AuthError::NotFound => StatusCode::NOT_FOUND,
            AuthError::Forbidden => StatusCode::FORBIDDEN,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

use crate::common::http_error::AppError;
impl From<AuthError> for AppError {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::InvalidCredentials => {
                AppError::Unauthorized("Invalid credentials".to_string())
            }
            AuthError::UserAlreadyExists => AppError::Conflict("User already exists".to_string()),
            AuthError::DatabaseError(e) => AppError::InternalError(e.to_string()),
            AuthError::HashError(e) => AppError::InternalError(e),
            AuthError::InvalidSession => AppError::Unauthorized("Invalid session".to_string()),
            AuthError::Unauthorized => AppError::Unauthorized("Unauthorized".to_string()),
            AuthError::InvalidInput(msg) => AppError::ValidationError(msg),
            AuthError::NotFound => AppError::NotFound("Not found".to_string()),
            AuthError::Forbidden => AppError::Forbidden("Forbidden".to_string()),
        }
    }
}
