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
            AuthError::DatabaseError(_) | AuthError::HashError(_) => {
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
