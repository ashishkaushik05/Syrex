use super::models::{CreateOrgRequest, Organization, UpdateOrgRequest};
use crate::business::metadata::{OrganizationId, OrganizationType};
use sqlx::{PgPool, QueryBuilder};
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
    search: Option<String>,
    include_deleted: bool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Organization>, i64), sqlx::Error> {
    // 1. Build Count Query
    let mut count_qb = QueryBuilder::new("SELECT count(*) as count FROM organizations WHERE 1=1 ");

    if !include_deleted {
        count_qb.push(" AND deleted_at IS NULL");
    }
    if let Some(ref t) = org_type {
        count_qb.push(" AND type = ");
        count_qb.push_bind(t.to_string());
    }
    if let Some(pid) = parent_id {
        count_qb.push(" AND parent_id = ");
        count_qb.push_bind(pid.0);
    }
    if let Some(ref s) = search {
        count_qb.push(" AND name ILIKE ");
        count_qb.push_bind(format!("%{}%", s));
    }

    tracing::info!(
        "list_orgs: Building count query with filters - org_type={:?}, parent_id={:?}, search={:?}, include_deleted={}",
        org_type,
        parent_id,
        search,
        include_deleted
    );

    let count_result = count_qb.build().fetch_one(pool).await?;
    let total: i64 = sqlx::Row::get(&count_result, "count");

    tracing::info!("list_orgs: Total count = {}", total);

    // 2. Build Data Query
    // IMPORTANT: Column names in SELECT must match struct field names exactly when using build_query_as
    // The Organization struct has field 'org_type', so we MUST alias 'type' column as 'org_type'
    let mut qb = QueryBuilder::new(
        r#"SELECT 
            id, name, type as org_type, parent_id, created_at, updated_at, deleted_at 
           FROM organizations WHERE 1=1 "#,
    );

    if !include_deleted {
        qb.push(" AND deleted_at IS NULL");
    }
    if let Some(t) = org_type {
        qb.push(" AND type = ");
        qb.push_bind(t.to_string());
    }
    if let Some(pid) = parent_id {
        qb.push(" AND parent_id = ");
        qb.push_bind(pid.0);
    }
    if let Some(s) = search {
        qb.push(" AND name ILIKE ");
        qb.push_bind(format!("%{}%", s));
    }

    qb.push(" ORDER BY created_at DESC LIMIT ");
    qb.push_bind(limit.unwrap_or(20));
    qb.push(" OFFSET ");
    qb.push_bind(offset.unwrap_or(0));

    tracing::info!(
        "list_orgs: Executing data query with limit={}, offset={}",
        limit.unwrap_or(20),
        offset.unwrap_or(0)
    );

    let orgs = qb
        .build_query_as::<Organization>()
        .fetch_all(pool)
        .await
        .map_err(|e| {
            tracing::error!(
                "list_orgs: Database error while fetching organizations: {:?}",
                e
            );
            e
        })?;

    tracing::info!(
        "list_orgs: Successfully fetched {} organizations",
        orgs.len()
    );

    Ok((orgs, total))
}

pub async fn restore_org(pool: &PgPool, id: OrganizationId) -> Result<Organization, sqlx::Error> {
    sqlx::query_as(
        r#"
        UPDATE organizations
        SET deleted_at = NULL
        WHERE id = $1
        RETURNING
            id,
            name,
            type,
            parent_id,
            created_at,
            updated_at,
            deleted_at
        "#,
    )
    .bind(id.0)
    .fetch_one(pool)
    .await
}

pub async fn get_hierarchy(
    pool: &PgPool,
    id: OrganizationId,
) -> Result<Vec<Organization>, sqlx::Error> {
    sqlx::query_as(
        r#"
        WITH RECURSIVE hierarchy AS (
            SELECT
                id, name, type, parent_id, created_at, updated_at, deleted_at, 1 as level
            FROM organizations
            WHERE id = $1
            
            UNION ALL
            
            SELECT
                c.id, c.name, c.type, c.parent_id, c.created_at, c.updated_at, c.deleted_at, p.level + 1
            FROM organizations c
            JOIN hierarchy p ON c.parent_id = p.id
        )
        SELECT 
            id,
            name,
            type,
            parent_id,
            created_at,
            updated_at,
            deleted_at
        FROM hierarchy
        ORDER BY level, name
        "#,
    )
    .bind(id.0)
    .fetch_all(pool)
    .await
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
pub async fn assign_user<'e, E>(
    executor: E,
    user_id: Uuid,
    org_id: OrganizationId,
) -> Result<(), sqlx::Error>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    sqlx::query!(
        r#"
        INSERT INTO user_org_assignments (user_id, org_id)
        VALUES ($1, $2)
        ON CONFLICT (user_id, org_id) DO NOTHING
        "#,
        user_id,
        org_id.0
    )
    .execute(executor)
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
