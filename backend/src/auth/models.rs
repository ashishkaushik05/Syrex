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

// ... (skipping some struct defs if needed, or I can just target the top of the file)
// Actually, asking to replace lines 6-112 is risky if I don't include everything in between.
// I will just add the function and update the struct separately or use multi_replace.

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
    /// Permissions scoped by OrganizationId
    pub permissions: std::collections::HashMap<
        crate::business::metadata::OrganizationId,
        std::collections::HashSet<PermissionKey>,
    >,
    /// Hierarchy cache: OrgId -> ParentId (if any)
    pub org_hierarchy: std::collections::HashMap<
        crate::business::metadata::OrganizationId,
        Option<crate::business::metadata::OrganizationId>,
    >,
}

impl Identity {
    /// Check if user has a specific permission in a specific organization
    /// Performs recursive check up the hierarchy
    pub fn has_permission(
        &self,
        org_id: crate::business::metadata::OrganizationId,
        permission: PermissionKey,
    ) -> bool {
        let mut current_org = Some(org_id);

        while let Some(oid) = current_org {
            // 1. Check if user has permission in this org
            if let Some(perms) = self.permissions.get(&oid) {
                if perms.contains(&permission) {
                    return true;
                }
            }

            // 2. Move to parent org
            current_org = self.org_hierarchy.get(&oid).cloned().flatten();
        }

        false
    }

    /// Check if user belongs to a specific organization (direct membership)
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
    #[serde(default)]
    #[validate(custom(function = "validate_phone"))]
    pub phone: Option<String>,
    #[serde(default)]
    #[validate(email)]
    pub email: Option<String>,
    // Password validation is optional on login (we just check match),
    // but useful to fail fast on obvious bad input.
    pub password: String,
}

impl fmt::Debug for LoginRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginRequest")
            .field("phone", &self.phone)
            .field("email", &self.email)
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
    pub user: UserProfile,
    pub organizations: Vec<UserOrgSummary>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct BatchAssignRequest {
    pub user_ids: Vec<Uuid>,
    pub target_org_id: Uuid,
    pub role_ids: Vec<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::business::metadata::OrganizationId;
    use crate::iam::models::PermissionKey;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn test_identity_has_permission_hierarchy() {
        let root_org = OrganizationId(Uuid::new_v4());
        let region_org = OrganizationId(Uuid::new_v4());
        let branch_org = OrganizationId(Uuid::new_v4());

        // Hierarchy: Root -> Region -> Branch
        let mut hierarchy = HashMap::new();
        hierarchy.insert(branch_org, Some(region_org));
        hierarchy.insert(region_org, Some(root_org));
        hierarchy.insert(root_org, None);

        // Permissions:
        // Root has 'OrgManage'
        // Region has 'UsersRead'
        // Branch has nothing
        let mut permissions = HashMap::new();
        let mut root_perms = HashSet::new();
        root_perms.insert(PermissionKey::OrgManage);
        permissions.insert(root_org, root_perms);

        let mut region_perms = HashSet::new();
        region_perms.insert(PermissionKey::UsersRead);
        permissions.insert(region_org, region_perms);

        let identity = Identity {
            user_id: Uuid::new_v4(),
            phone: "123".to_string(),
            orgs: vec![],
            permissions,
            org_hierarchy: hierarchy,
        };

        // 1. Check direct permission
        assert!(identity.has_permission(root_org, PermissionKey::OrgManage));
        assert!(identity.has_permission(region_org, PermissionKey::UsersRead));

        // 2. Check cascaded permission (Branch inherits from Region & Root)
        // Branch should have UsersRead (from Region)
        assert!(identity.has_permission(branch_org, PermissionKey::UsersRead));
        // Branch should have OrgManage (from Root)
        assert!(identity.has_permission(branch_org, PermissionKey::OrgManage));

        // 3. Check specific permission (Region inherits from Root)
        // Region should have OrgManage
        assert!(identity.has_permission(region_org, PermissionKey::OrgManage));

        // 4. Check missing permission
        assert!(!identity.has_permission(root_org, PermissionKey::UsersRead)); // Parent doesn't inherit from Child
    }
}
