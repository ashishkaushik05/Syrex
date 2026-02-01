use super::models::{CreateOrgRequest, Organization, UpdateOrgRequest};
use crate::business::metadata::{OrganizationId, OrganizationType};
use sqlx::PgPool;
use uuid::Uuid;

/// Purpose: Create a new organization
/// Inputs: pool, id, request
/// Output: Created organization
/// Errors: Database errors
pub async fn create_org(
    pool: &PgPool,
    id: OrganizationId,
    req: CreateOrgRequest,
) -> Result<Organization, sqlx::Error> {
    sqlx::query_as!(
        Organization,
        r#"
        INSERT INTO organizations (id, name, type, parent_id)
        VALUES ($1, $2, $3, $4)
        RETURNING
            id as "id: OrganizationId",
            name,
            type as "org_type: OrganizationType",
            parent_id as "parent_id: OrganizationId",
            created_at as "created_at!",
            updated_at as "updated_at!",
            deleted_at
        "#,
        id.0,
        req.name,
        req.org_type.to_string(),
        req.parent_id.map(|p| p.0)
    )
    .fetch_one(pool)
    .await
}

/// Purpose: Get organization by ID
/// Inputs: pool, id
/// Output: Optional organization
/// Errors: Database errors
pub async fn get_org(
    pool: &PgPool,
    id: OrganizationId,
) -> Result<Option<Organization>, sqlx::Error> {
    sqlx::query_as!(
        Organization,
        r#"
        SELECT
            id as "id: OrganizationId",
            name,
            type as "org_type: OrganizationType",
            parent_id as "parent_id: OrganizationId",
            created_at as "created_at!",
            updated_at as "updated_at!",
            deleted_at
        FROM organizations
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

/// Purpose: List organizations with optional filters
/// Inputs: pool, org_type, parent_id, include_deleted, limit, offset
/// Output: List of organizations
/// Errors: Database errors
pub async fn list_orgs(
    pool: &PgPool,
    org_type: Option<OrganizationType>,
    parent_id: Option<OrganizationId>,
    include_deleted: bool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<Organization>, sqlx::Error> {
    let limit = limit.unwrap_or(100).min(1000);
    let offset = offset.unwrap_or(0);

    // Build query based on filters
    if let Some(org_type) = org_type {
        if include_deleted {
            sqlx::query_as!(
                Organization,
                r#"
                SELECT
                    id as "id: OrganizationId",
                    name,
                    type as "org_type: OrganizationType",
                    parent_id as "parent_id: OrganizationId",
                    created_at as "created_at!",
                    updated_at as "updated_at!",
                    deleted_at
                FROM organizations
                WHERE type = $1
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#,
                org_type.to_string(),
                limit,
                offset
            )
            .fetch_all(pool)
            .await
        } else {
            sqlx::query_as!(
                Organization,
                r#"
                SELECT
                    id as "id: OrganizationId",
                    name,
                    type as "org_type: OrganizationType",
                    parent_id as "parent_id: OrganizationId",
                    created_at as "created_at!",
                    updated_at as "updated_at!",
                    deleted_at
                FROM organizations
                WHERE type = $1 AND deleted_at IS NULL
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#,
                org_type.to_string(),
                limit,
                offset
            )
            .fetch_all(pool)
            .await
        }
    } else if let Some(parent_id) = parent_id {
        if include_deleted {
            sqlx::query_as!(
                Organization,
                r#"
                SELECT
                    id as "id: OrganizationId",
                    name,
                    type as "org_type: OrganizationType",
                    parent_id as "parent_id: OrganizationId",
                    created_at as "created_at!",
                    updated_at as "updated_at!",
                    deleted_at
                FROM organizations
                WHERE parent_id = $1
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#,
                parent_id.0,
                limit,
                offset
            )
            .fetch_all(pool)
            .await
        } else {
            sqlx::query_as!(
                Organization,
                r#"
                SELECT
                    id as "id: OrganizationId",
                    name,
                    type as "org_type: OrganizationType",
                    parent_id as "parent_id: OrganizationId",
                    created_at as "created_at!",
                    updated_at as "updated_at!",
                    deleted_at
                FROM organizations
                WHERE parent_id = $1 AND deleted_at IS NULL
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#,
                parent_id.0,
                limit,
                offset
            )
            .fetch_all(pool)
            .await
        }
    } else {
        if include_deleted {
            sqlx::query_as!(
                Organization,
                r#"
                SELECT
                    id as "id: OrganizationId",
                    name,
                    type as "org_type: OrganizationType",
                    parent_id as "parent_id: OrganizationId",
                    created_at as "created_at!",
                    updated_at as "updated_at!",
                    deleted_at
                FROM organizations
                ORDER BY created_at DESC
                LIMIT $1 OFFSET $2
                "#,
                limit,
                offset
            )
            .fetch_all(pool)
            .await
        } else {
            sqlx::query_as!(
                Organization,
                r#"
                SELECT
                    id as "id: OrganizationId",
                    name,
                    type as "org_type: OrganizationType",
                    parent_id as "parent_id: OrganizationId",
                    created_at as "created_at!",
                    updated_at as "updated_at!",
                    deleted_at
                FROM organizations
                WHERE deleted_at IS NULL
                ORDER BY created_at DESC
                LIMIT $1 OFFSET $2
                "#,
                limit,
                offset
            )
            .fetch_all(pool)
            .await
        }
    }
}

/// Purpose: Update organization
/// Inputs: pool, id, request
/// Output: Updated organization
/// Errors: Database errors
pub async fn update_org(
    pool: &PgPool,
    id: OrganizationId,
    req: UpdateOrgRequest,
) -> Result<Organization, sqlx::Error> {
    // Get current org to preserve unchanged fields
    let current = get_org(pool, id).await?.ok_or(sqlx::Error::RowNotFound)?;

    let name = req.name.unwrap_or(current.name);
    let parent_id = if req.parent_id.is_some() {
        req.parent_id
    } else {
        current.parent_id
    };

    sqlx::query_as!(
        Organization,
        r#"
        UPDATE organizations
        SET name = $2, parent_id = $3
        WHERE id = $1
        RETURNING
            id as "id: OrganizationId",
            name,
            type as "org_type: OrganizationType",
            parent_id as "parent_id: OrganizationId",
            created_at as "created_at!",
            updated_at as "updated_at!",
            deleted_at
        "#,
        id.0,
        name,
        parent_id.map(|p| p.0)
    )
    .fetch_one(pool)
    .await
}

/// Purpose: Soft delete organization
/// Inputs: pool, id
/// Output: Updated organization
/// Errors: Database errors
pub async fn delete_org(pool: &PgPool, id: OrganizationId) -> Result<Organization, sqlx::Error> {
    sqlx::query_as!(
        Organization,
        r#"
        UPDATE organizations
        SET deleted_at = NOW()
        WHERE id = $1
        RETURNING
            id as "id: OrganizationId",
            name,
            type as "org_type: OrganizationType",
            parent_id as "parent_id: OrganizationId",
            created_at as "created_at!",
            updated_at as "updated_at!",
            deleted_at
        "#,
        id.0
    )
    .fetch_one(pool)
    .await
}

/// Purpose: Assign user to organization
/// Inputs: pool, user_id, org_id
/// Output: Unit
/// Errors: Database errors
pub async fn assign_user(
    pool: &PgPool,
    user_id: Uuid,
    org_id: OrganizationId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO user_org_assignments (user_id, org_id)
        VALUES ($1, $2)
        ON CONFLICT (user_id, org_id) DO NOTHING
        "#,
        user_id,
        org_id.0
    )
    .execute(pool)
    .await?;

    Ok(())
}

/// Purpose: Unassign user from organization
/// Inputs: pool, user_id, org_id
/// Output: Unit
/// Errors: Database errors
pub async fn unassign_user(
    pool: &PgPool,
    user_id: Uuid,
    org_id: OrganizationId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        DELETE FROM user_org_assignments
        WHERE user_id = $1 AND org_id = $2
        "#,
        user_id,
        org_id.0
    )
    .execute(pool)
    .await?;

    Ok(())
}

/// Purpose: List users assigned to an organization
/// Inputs: pool, org_id
/// Output: List of user IDs
/// Errors: Database errors
pub async fn list_users_for_org(
    pool: &PgPool,
    org_id: OrganizationId,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let records = sqlx::query!(
        r#"
        SELECT user_id
        FROM user_org_assignments
        WHERE org_id = $1
        "#,
        org_id.0
    )
    .fetch_all(pool)
    .await?;

    Ok(records.into_iter().map(|r| r.user_id).collect())
}

/// Purpose: List organizations for a user
/// Inputs: pool, user_id
/// Output: List of organizations
/// Errors: Database errors
pub async fn list_orgs_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<Organization>, sqlx::Error> {
    sqlx::query_as!(
        Organization,
        r#"
        SELECT
            o.id as "id: OrganizationId",
            o.name,
            o.type as "org_type: OrganizationType",
            o.parent_id as "parent_id: OrganizationId",
            o.created_at as "created_at!",
            o.updated_at as "updated_at!",
            o.deleted_at
        FROM organizations o
        INNER JOIN user_org_assignments uoa ON o.id = uoa.org_id
        WHERE uoa.user_id = $1 AND o.deleted_at IS NULL
        ORDER BY o.created_at DESC
        "#,
        user_id
    )
    .fetch_all(pool)
    .await
}
