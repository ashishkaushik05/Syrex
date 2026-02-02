use super::errors::OrgError;
use super::models::{CreateOrgRequest, Organization, UpdateOrgRequest};
use super::repo;
use crate::business::metadata::OrganizationId;
use sqlx::PgPool;
use std::collections::HashSet;
use uuid::Uuid;

/// Purpose: Create a new organization
/// Inputs: pool, request
/// Output: Created organization
/// Errors: InvalidData, ParentNotFound, CycleDetected, Database
pub async fn create_org(pool: &PgPool, req: CreateOrgRequest) -> Result<Organization, OrgError> {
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

    // Create organization
    let id = OrganizationId(Uuid::new_v4());
    Ok(repo::create_org(pool, id, req).await?)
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
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Organization>, i64), OrgError> {
    Ok(repo::list_orgs(
        pool,
        org_type,
        parent_id,
        search,
        include_deleted.unwrap_or(false),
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
) -> Result<Vec<Organization>, OrgError> {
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
    repo::get_org(pool, id).await?.ok_or(OrgError::NotFound)?;

    // Validate name if provided
    if let Some(ref name) = req.name {
        if name.trim().is_empty() {
            return Err(OrgError::InvalidData("Name cannot be empty".to_string()));
        }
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

/// Purpose: List users for organization
/// Inputs: pool, org_id
/// Output: List of user IDs
/// Errors: Database
pub async fn list_users_for_org(
    pool: &PgPool,
    org_id: OrganizationId,
) -> Result<Vec<Uuid>, OrgError> {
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
