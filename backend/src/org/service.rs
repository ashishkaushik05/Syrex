use super::errors::OrgError;
use super::models::{CreateOrgRequest, OrgHierarchyNode, Organization, UpdateOrgRequest};
use super::repo;
use crate::business::metadata::{OrganizationId, OrganizationStatus, UserId};
use crate::iam::repo as iam_repo;
use sqlx::PgPool;
use std::collections::HashSet;
use uuid::Uuid;

/// Purpose: Create a new organization
/// Inputs: pool, creator_id, request
/// Output: Created organization
/// Errors: InvalidData, ParentNotFound, CycleDetected, Database
pub async fn create_org(
    pool: &PgPool,
    creator_id: UserId,
    req: CreateOrgRequest,
) -> Result<Organization, OrgError> {
    // Validation
    if req.name.trim().is_empty() {
        return Err(OrgError::InvalidData("Name cannot be empty".to_string()));
    }

    // Verify parent exists if specified
    if let Some(parent_id) = req.parent_id {
        repo::get_org(pool, parent_id)
            .await?
            .ok_or(OrgError::ParentNotFound)?;
    }

    // Validation: Cannot be active without a manager
    if req.status == OrganizationStatus::Active {
        if let Some(manager_id) = req.manager_id {
            // Verify manager is active
            let user_status = sqlx::query!("SELECT status FROM users WHERE id = $1", manager_id.0)
                .fetch_optional(pool)
                .await?
                .map(|r| r.status)
                .ok_or(OrgError::UserNotFound)?;

            if user_status != "active" {
                return Err(OrgError::InvalidData(
                    "Manager must be an active user".to_string(),
                ));
            }
        } else {
            return Err(OrgError::InvalidData(
                "Cannot create active organization without a manager".to_string(),
            ));
        }
    }

    // Create organization
    let id = OrganizationId(Uuid::new_v4());
    tracing::info!("Creating org with ID: {}", id.0);
    let org = repo::create_org(pool, id, req).await?;

    // Auto-assign creator to the organization
    // 1. Assign user to org
    tracing::info!("Assigning creator {} to org {}", creator_id.0, id.0);
    repo::assign_user(pool, creator_id.0, id).await?;

    // 2. Fetch "Admin" role
    let admin_role = iam_repo::get_role_by_name(pool, "Admin")
        .await?
        .ok_or_else(|| {
            tracing::error!("Admin role not found during org creation");
            OrgError::Database(sqlx::Error::RowNotFound)
        })?;

    // 3. Assign Admin role to creator
    tracing::info!("Assigning Admin role to creator");
    iam_repo::assign_role_to_user(pool, admin_role.id, creator_id, id).await?;

    tracing::info!("Organization creation and setup complete");

    Ok(org)
}

/// Purpose: Get organization by ID
/// Inputs: pool, id
/// Output: Optional organization
/// Errors: Database
pub async fn get_org(pool: &PgPool, id: OrganizationId) -> Result<Option<Organization>, OrgError> {
    Ok(repo::get_org(pool, id).await?)
}

/// Purpose: List organizations with filters
/// Inputs: pool, filters
/// Output: List of organizations
/// Errors: Database
pub async fn list_orgs(
    pool: &PgPool,
    org_type: Option<crate::business::metadata::OrganizationType>,
    parent_id: Option<OrganizationId>,
    search: Option<String>,
    include_deleted: Option<bool>,
    status: Option<OrganizationStatus>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Organization>, i64), OrgError> {
    Ok(repo::list_orgs(
        pool,
        org_type,
        parent_id,
        search,
        include_deleted,
        status,
        limit,
        offset,
    )
    .await?)
}

/// Purpose: Restore a soft-deleted organization
/// Inputs: pool, id
/// Output: Restored organization
/// Errors: NotFound, Database
pub async fn restore_org(pool: &PgPool, id: OrganizationId) -> Result<Organization, OrgError> {
    Ok(repo::restore_org(pool, id).await?)
}

/// Purpose: Get organization hierarchy
/// Inputs: pool, id
/// Output: List of ancestors and descendants
/// Errors: Database
pub async fn get_hierarchy(
    pool: &PgPool,
    id: OrganizationId,
) -> Result<Vec<OrgHierarchyNode>, OrgError> {
    Ok(repo::get_hierarchy(pool, id).await?)
}

/// Purpose: Update organization
/// Inputs: pool, id, request
/// Output: Updated organization
/// Errors: NotFound, InvalidData, ParentNotFound, CycleDetected, Database
pub async fn update_org(
    pool: &PgPool,
    id: OrganizationId,
    req: UpdateOrgRequest,
) -> Result<Organization, OrgError> {
    // Verify organization exists
    let current_org = repo::get_org(pool, id).await?.ok_or(OrgError::NotFound)?;
    let current_status = current_org.status;
    let current_manager_id = current_org.manager_id;

    // Validate name if provided
    if let Some(ref name) = req.name
        && name.trim().is_empty()
    {
        return Err(OrgError::InvalidData("Name cannot be empty".to_string()));
    }

    // Verify parent exists if specified
    if let Some(parent_id) = req.parent_id {
        repo::get_org(pool, parent_id)
            .await?
            .ok_or(OrgError::ParentNotFound)?;

        // Prevent self-parent
        if parent_id == id {
            return Err(OrgError::CycleDetected);
        }

        // Prevent cycles by checking if new parent is a descendant
        if is_descendant(pool, id, parent_id).await? {
            return Err(OrgError::CycleDetected);
        }
    }

    // Validation: Active status checks
    let target_status = req.status.unwrap_or(current_status);
    let target_manager_id = req.manager_id.or(current_manager_id);

    if target_status == OrganizationStatus::Active {
        if let Some(manager_id) = target_manager_id {
            // If manager is changing OR status is changing to active, verify manager
            // (Optimization: we could skip if manager isn't changing and org was already active,
            // but checking user status is safer in case manager was deactivated)
            let user_status = sqlx::query!("SELECT status FROM users WHERE id = $1", manager_id.0)
                .fetch_optional(pool)
                .await?
                .map(|r| r.status)
                .ok_or(OrgError::UserNotFound)?;

            if user_status != "active" {
                return Err(OrgError::InvalidData(
                    "Manager must be an active user".to_string(),
                ));
            }
        } else {
            return Err(OrgError::InvalidData(
                "Cannot set organization to Active without a manager".to_string(),
            ));
        }
    }

    // Update organization
    Ok(repo::update_org(pool, id, req).await?)
}

/// Purpose: Soft delete organization
/// Inputs: pool, id
/// Output: Updated organization
/// Errors: NotFound, Database
pub async fn delete_org(pool: &PgPool, id: OrganizationId) -> Result<Organization, OrgError> {
    // Verify organization exists
    repo::get_org(pool, id).await?.ok_or(OrgError::NotFound)?;

    Ok(repo::delete_org(pool, id).await?)
}

/// Purpose: Assign user to organization
/// Inputs: pool, user_id, org_id
/// Output: Unit
/// Errors: NotFound, UserNotFound, Database
pub async fn assign_user(
    pool: &PgPool,
    user_id: Uuid,
    org_id: OrganizationId,
) -> Result<(), OrgError> {
    // Verify organization exists
    repo::get_org(pool, org_id)
        .await?
        .ok_or(OrgError::NotFound)?;

    // Verify user exists
    let user_exists = sqlx::query!("SELECT id FROM users WHERE id = $1", user_id)
        .fetch_optional(pool)
        .await?
        .is_some();

    if !user_exists {
        return Err(OrgError::UserNotFound);
    }

    Ok(repo::assign_user(pool, user_id, org_id).await?)
}

/// Purpose: Unassign user from organization
/// Inputs: pool, user_id, org_id
/// Output: Unit
/// Errors: Database
pub async fn unassign_user(
    pool: &PgPool,
    user_id: Uuid,
    org_id: OrganizationId,
) -> Result<(), OrgError> {
    Ok(repo::unassign_user(pool, user_id, org_id).await?)
}

use crate::auth::models::UserProfile;

/// Purpose: List users for organization
/// Inputs: pool, org_id
/// Output: List of user profiles
/// Errors: Database
pub async fn list_users_for_org(
    pool: &PgPool,
    org_id: OrganizationId,
) -> Result<Vec<UserProfile>, OrgError> {
    Ok(repo::list_users_for_org(pool, org_id).await?)
}

/// Purpose: List organizations for user
/// Inputs: pool, user_id
/// Output: List of organizations
/// Errors: Database
pub async fn list_orgs_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<Organization>, OrgError> {
    Ok(repo::list_orgs_for_user(pool, user_id).await?)
}

/// Helper: Check if potential_descendant is a descendant of ancestor
/// This prevents cycles when updating parent_id
async fn is_descendant(
    pool: &PgPool,
    ancestor: OrganizationId,
    potential_descendant: OrganizationId,
) -> Result<bool, OrgError> {
    let mut visited = HashSet::new();
    let mut current = Some(potential_descendant);

    while let Some(org_id) = current {
        if org_id == ancestor {
            return Ok(true);
        }

        if visited.contains(&org_id) {
            // Cycle detected in existing data
            return Ok(false);
        }

        visited.insert(org_id);

        // Get parent
        let org = repo::get_org(pool, org_id).await?;
        current = org.and_then(|o| o.parent_id);
    }

    Ok(false)
}
