use crate::common::http_error::{AppError, FieldError};
use actix_web::{Error, FromRequest, HttpRequest, dev::Payload, error::ErrorBadRequest, web};
use futures_util::future::{FutureExt, LocalBoxFuture};
use uuid::Uuid;
use validator::Validate;

/// Wrapper for validating JSON payloads
pub struct ValidatedJson<T>(pub T);

impl<T> FromRequest for ValidatedJson<T>
where
    T: serde::de::DeserializeOwned + Validate + 'static,
{
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        let mut payload = payload.take();

        async move {
            let json = web::Json::<T>::from_request(&req, &mut payload).await?;
            if let Err(e) = json.validate() {
                let fields = e
                    .field_errors()
                    .iter()
                    .map(|(field, errs)| {
                        FieldError {
                            field: field.to_string(),
                            // Use the message from the first error, or default to code
                            message: errs
                                .first()
                                .map(|e| {
                                    e.message
                                        .as_ref()
                                        .map(|c| c.to_string())
                                        .unwrap_or_else(|| e.code.to_string())
                                })
                                .unwrap_or_else(|| "Invalid value".to_string()),
                        }
                    })
                    .collect();
                return Err(AppError::StructuredValidation(fields).into());
            }
            Ok(ValidatedJson(json.into_inner()))
        }
        .boxed_local()
    }
}

impl<T> ValidatedJson<T> {
    pub fn into_inner(self) -> T {
        self.0
    }
}

/// Wrapper for validating Query parameters
pub struct ValidatedQuery<T>(pub T);

impl<T> FromRequest for ValidatedQuery<T>
where
    T: serde::de::DeserializeOwned + Validate + 'static,
{
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        let mut payload = payload.take();

        async move {
            let query = web::Query::<T>::from_request(&req, &mut payload).await?;
            if let Err(e) = query.validate() {
                let fields = e
                    .field_errors()
                    .iter()
                    .map(|(field, errs)| FieldError {
                        field: field.to_string(),
                        message: errs
                            .first()
                            .map(|e| {
                                e.message
                                    .as_ref()
                                    .map(|c| c.to_string())
                                    .unwrap_or_else(|| e.code.to_string())
                            })
                            .unwrap_or_else(|| "Invalid value".to_string()),
                    })
                    .collect();
                return Err(AppError::StructuredValidation(fields).into());
            }
            Ok(ValidatedQuery(query.into_inner()))
        }
        .boxed_local()
    }
}

impl<T> ValidatedQuery<T> {
    pub fn into_inner(self) -> T {
        self.0
    }
}

// ... helper functions ...
/// Validate string length is within bounds
pub fn validate_string_len(s: &str, min: usize, max: usize, field: &str) -> Result<(), Error> {
    let len = s.len();
    if len < min || len > max {
        return Err(ErrorBadRequest(format!(
            "{} must be between {} and {} characters",
            field, min, max
        )));
    }
    Ok(())
}

/// Validate phone number format (digits only, 10-15 chars)
pub fn validate_phone(phone: &str) -> Result<(), Error> {
    if !phone.chars().all(|c| c.is_ascii_digit()) {
        return Err(ErrorBadRequest("phone must contain only digits"));
    }
    if phone.len() < 10 || phone.len() > 15 {
        return Err(ErrorBadRequest("phone must be 10-15 digits"));
    }
    Ok(())
}

/// Validate email format (simple check)
pub fn validate_email(email: &str) -> Result<(), Error> {
    if !email.contains('@') || !email.contains('.') {
        return Err(ErrorBadRequest("invalid email format"));
    }
    if email.len() < 3 || email.len() > 254 {
        return Err(ErrorBadRequest("email length must be 3-254 characters"));
    }
    Ok(())
}

/// Validate pagination parameters
pub fn validate_pagination(limit: i64, offset: i64) -> Result<(), Error> {
    if !(1..=100).contains(&limit) {
        return Err(ErrorBadRequest("limit must be between 1 and 100"));
    }
    if offset < 0 {
        return Err(ErrorBadRequest("offset must be >= 0"));
    }
    Ok(())
}

/// Validate and parse UUID
pub fn validate_uuid(s: &str, field: &str) -> Result<Uuid, Error> {
    Uuid::parse_str(s).map_err(|_| ErrorBadRequest(format!("{} must be a valid UUID", field)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use validator::Validate;

    #[derive(Debug, Deserialize, Validate)]
    #[allow(dead_code)]
    struct TestRequest {
        #[validate(length(min = 3))]
        name: String,
    }

    #[test]
    fn test_validate_string_len() {
        assert!(validate_string_len("hello", 1, 10, "name").is_ok());
        assert!(validate_string_len("", 1, 10, "name").is_err());
        assert!(validate_string_len("verylongstring", 1, 5, "name").is_err());
    }

    #[test]
    fn test_validate_phone() {
        assert!(validate_phone("1234567890").is_ok());
        assert!(validate_phone("123456789012345").is_ok());
        assert!(validate_phone("123").is_err());
        assert!(validate_phone("12345abc90").is_err());
    }

    #[test]
    fn test_validate_email() {
        assert!(validate_email("test@example.com").is_ok());
        assert!(validate_email("invalid").is_err());
        assert!(validate_email("@.").is_err());
    }

    #[test]
    fn test_validate_pagination() {
        assert!(validate_pagination(20, 0).is_ok());
        assert!(validate_pagination(100, 100).is_ok());
        assert!(validate_pagination(0, 0).is_err());
        assert!(validate_pagination(101, 0).is_err());
        assert!(validate_pagination(20, -1).is_err());
    }
}
