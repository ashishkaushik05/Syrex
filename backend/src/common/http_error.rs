use actix_web::{HttpResponse, error::ResponseError, http::StatusCode};
use serde::Serialize;
use std::fmt;

/// Standard error response format
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: ErrorDetail,
}

#[derive(Debug, Serialize, Clone)]
pub struct FieldError {
    pub field: String,
    pub message: String, // Description of the error
}

#[derive(Debug, Serialize)]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<FieldError>>,
}

/// Application-wide error type
#[derive(Debug)]
pub enum AppError {
    ValidationError(String),
    StructuredValidation(Vec<FieldError>),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    RateLimitExceeded { retry_after: u64 },
    Timeout,
    InternalError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            AppError::StructuredValidation(fields) => {
                write!(f, "Validation failed: {} fields", fields.len())
            }
            AppError::Unauthorized(msg) => write!(f, "Unauthorized: {}", msg),
            AppError::Forbidden(msg) => write!(f, "Forbidden: {}", msg),
            AppError::NotFound(msg) => write!(f, "Not found: {}", msg),
            AppError::Conflict(msg) => write!(f, "Conflict: {}", msg),
            AppError::RateLimitExceeded { retry_after } => {
                write!(
                    f,
                    "Rate limit exceeded, retry after {} seconds",
                    retry_after
                )
            }
            AppError::Timeout => write!(f, "Request timeout"),
            AppError::InternalError(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            AppError::ValidationError(_) => StatusCode::BAD_REQUEST,
            AppError::StructuredValidation(_) => StatusCode::BAD_REQUEST,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::RateLimitExceeded { .. } => StatusCode::TOO_MANY_REQUESTS,
            AppError::Timeout => StatusCode::GATEWAY_TIMEOUT,
            AppError::InternalError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let (code, message, fields) = match self {
            AppError::ValidationError(msg) => ("validation_error", msg.clone(), None),
            AppError::StructuredValidation(errs) => (
                "validation_error",
                "Input validation failed".to_string(),
                Some(errs.clone()),
            ),
            AppError::Unauthorized(msg) => ("unauthorized", msg.clone(), None),
            AppError::Forbidden(msg) => ("forbidden", msg.clone(), None),
            AppError::NotFound(msg) => ("not_found", msg.clone(), None),
            AppError::Conflict(msg) => ("conflict", msg.clone(), None),
            AppError::RateLimitExceeded { retry_after } => (
                "rate_limit_exceeded",
                format!("Too many requests, retry after {} seconds", retry_after),
                None,
            ),
            AppError::Timeout => ("timeout", "Request timeout".to_string(), None),
            AppError::InternalError(msg) => ("internal_error", msg.clone(), None),
        };

        let mut response = HttpResponse::build(self.status_code()).json(ErrorResponse {
            error: ErrorDetail {
                code: code.to_string(),
                message,
                fields,
            },
        });

        // Add Retry-After header for rate limit errors
        if let AppError::RateLimitExceeded { retry_after } = self {
            response.headers_mut().insert(
                actix_web::http::header::RETRY_AFTER,
                actix_web::http::header::HeaderValue::from_str(&retry_after.to_string())
                    .unwrap_or(actix_web::http::header::HeaderValue::from_static("60")),
            );
        }

        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_status_codes() {
        assert_eq!(
            AppError::ValidationError("test".to_string()).status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AppError::Unauthorized("test".to_string()).status_code(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            AppError::RateLimitExceeded { retry_after: 60 }.status_code(),
            StatusCode::TOO_MANY_REQUESTS
        );
    }
}
