use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::{Validate, ValidationError};

fn validate_phone(phone: &str) -> Result<(), ValidationError> {
    if !phone.chars().all(|c| c.is_ascii_digit()) {
        return Err(ValidationError::new("phone_digits_only"));
    }
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub phone: String,
    pub name: Option<String>,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate, Serialize)]
pub struct UpdateProfileRequest {
    #[validate(length(max = 100))]
    pub name: Option<String>,
    #[validate(email)]
    pub email: Option<String>,
    #[validate(url)]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserProfile {
    pub id: Uuid,
    pub phone: String,
    pub name: Option<String>,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserProfile {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            phone: user.phone,
            name: user.name,
            email: user.email,
            avatar_url: user.avatar_url,
            status: user.status,
            created_at: user.created_at,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

use crate::iam::models::PermissionKey;

#[derive(Debug, Deserialize, Clone)]
pub struct Identity {
    pub user_id: Uuid,
    pub phone: String,
    /// All organization IDs the user belongs to
    pub orgs: Vec<Uuid>,
    /// All effective permissions across all orgs (cached for O(1) lookup)
    pub permissions: std::collections::HashSet<PermissionKey>,
}

impl Identity {
    /// Check if user has a specific permission (O(1) lookup)
    pub fn has_permission(&self, permission: PermissionKey) -> bool {
        self.permissions.contains(&permission)
    }

    /// Check if user belongs to a specific organization
    pub fn in_org(&self, org_id: Uuid) -> bool {
        self.orgs.contains(&org_id)
    }
}

use std::fmt;

#[derive(Deserialize, Serialize, Validate)]
pub struct NewUser {
    #[validate(length(min = 10, max = 15), custom(function = "validate_phone"))]
    pub phone: String,
    #[validate(length(min = 8, message = "Password must be at least 8 characters"))]
    pub password: String,
}

impl fmt::Debug for NewUser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NewUser")
            .field("phone", &self.phone)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

#[derive(Deserialize, Serialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 10, max = 15), custom(function = "validate_phone"))]
    pub phone: String,
    // Password validation is optional on login (we just check match),
    // but useful to fail fast on obvious bad input.
    pub password: String,
}

impl fmt::Debug for LoginRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginRequest")
            .field("phone", &self.phone)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

// Custom validator for Secret on LoginRequest needs specific impl or reuse?
// derive(Validate) on Secret field works if we use `custom`.
// For `length` on Secret, validator might fail because Secret doesn't verify Deref to valid type for length?
// Wait, `Secret` does not implement `check_len`.
// So `#[validate(length)]` on `Secret` WILL FAILURE TO COMPILE.
// I must use `custom` only for Secret.

#[derive(Debug, Deserialize, Validate)]
pub struct ListUsersQuery {
    pub search: Option<String>,
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<i64>,
    #[validate(range(min = 0))]
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUserRequest {
    #[validate(length(max = 100))]
    pub name: Option<String>,
    #[validate(email)]
    pub email: Option<String>,
    #[validate(url)]
    pub avatar_url: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserOrgSummary {
    pub id: Uuid,
    pub name: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthMeResponse {
    #[serde(flatten)]
    pub user: UserProfile,
    pub orgs: Vec<UserOrgSummary>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct BatchAssignRequest {
    pub user_ids: Vec<Uuid>,
    pub target_org_id: Uuid,
    pub role_ids: Vec<Uuid>,
}
