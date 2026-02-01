use actix_web::{Error, error::ErrorBadRequest};
use uuid::Uuid;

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
    if limit < 1 || limit > 100 {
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
