use chrono::{DateTime, Utc};
use secrecy::Secret;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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

#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub name: Option<String>,
    pub email: Option<String>,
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

#[derive(Deserialize)]
pub struct NewUser {
    pub phone: String,
    pub password: Secret<String>,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub phone: String,
    pub password: Secret<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListUsersQuery {
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub email: Option<String>,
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
