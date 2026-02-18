use crate::auth::models::UserProfile;
use crate::business::metadata::{OrganizationId, OrganizationStatus, OrganizationType, UserId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Organization domain model
/// Represents a node in the business hierarchy
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Organization {
    pub id: OrganizationId,
    pub name: String,
    #[serde(rename = "type")]
    pub org_type: OrganizationType,
    pub parent_id: Option<OrganizationId>,
    pub manager_id: Option<UserId>,
    pub status: OrganizationStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

use validator::Validate;

/// Create organization request
#[derive(Debug, Deserialize, Validate, Serialize)]
pub struct CreateOrgRequest {
    #[validate(length(
        min = 1,
        max = 100,
        message = "Name must be between 1 and 100 characters"
    ))]
    pub name: String,
    #[serde(rename = "type")]
    pub org_type: OrganizationType,
    pub parent_id: Option<OrganizationId>,
    pub manager_id: Option<UserId>,
    #[serde(default)]
    pub status: OrganizationStatus,
}

/// Update organization request
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateOrgRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    pub parent_id: Option<OrganizationId>,
    pub manager_id: Option<UserId>,
    pub status: Option<OrganizationStatus>,
}

/// User-organization assignment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserOrgAssignment {
    pub user_id: Uuid,
    pub org_id: OrganizationId,
}

/// Query parameters for listing organizations
#[derive(Debug, Deserialize, Validate)]
pub struct ListOrgsFilters {
    pub org_type: Option<OrganizationType>,
    pub parent_id: Option<OrganizationId>,
    #[validate(length(max = 50))]
    pub search: Option<String>,
    pub status: Option<OrganizationStatus>,
    pub include_deleted: Option<bool>,
}

/// Organization hierarchy node with manager details
#[derive(Debug, Serialize)]
pub struct OrgHierarchyNode {
    #[serde(flatten)]
    pub org: Organization,
    pub manager: Option<UserProfile>,
}
