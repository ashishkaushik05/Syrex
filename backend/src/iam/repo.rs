use super::models::{
    CreatePermissionRequest, CreateRoleRequest, EffectivePermission, Permission, Role,
    UserRoleAssignment,
};
use crate::business::metadata::{OrganizationId, PermissionId, RoleId, UserId};
use sqlx::PgPool;
use std::collections::HashSet;

/// Create a new permission
pub async fn create_permission(
    pool: &PgPool,
    id: PermissionId,
    req: CreatePermissionRequest,
) -> Result<Permission, sqlx::Error> {
    sqlx::query_as!(
        Permission,
        r#"
        INSERT INTO permissions (id, key, description)
        VALUES ($1, $2, $3)
        RETURNING
            id as "id: PermissionId",
            key,
            description,
            created_at as "created_at!"
        "#,
        id.0,
        req.key,
        req.description
    )
    .fetch_one(pool)
    .await
}

/// Create a new role
pub async fn create_role(
    pool: &PgPool,
    id: RoleId,
    req: CreateRoleRequest,
) -> Result<Role, sqlx::Error> {
    sqlx::query_as!(
        Role,
        r#"
        INSERT INTO roles (id, name)
        VALUES ($1, $2)
        RETURNING
            id as "id: RoleId",
            name,
            created_at as "created_at!"
        "#,
        id.0,
        req.name
    )
    .fetch_one(pool)
    .await
}

/// Attach a permission to a role
pub async fn attach_permission_to_role(
    pool: &PgPool,
    role_id: RoleId,
    permission_id: PermissionId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO role_permissions (role_id, permission_id)
        VALUES ($1, $2)
        ON CONFLICT DO NOTHING
        "#,
        role_id.0,
        permission_id.0
    )
    .execute(pool)
    .await?;

    Ok(())
}

/// Assign a role to a user within an organization
pub async fn assign_role_to_user(
    pool: &PgPool,
    role_id: RoleId,
    user_id: UserId,
    org_id: OrganizationId,
) -> Result<UserRoleAssignment, sqlx::Error> {
    sqlx::query_as!(
        UserRoleAssignment,
        r#"
        INSERT INTO user_role_assignments (user_id, org_id, role_id)
        VALUES ($1, $2, $3)
        RETURNING
            user_id as "user_id: UserId",
            org_id as "org_id: OrganizationId",
            role_id as "role_id: RoleId"
        "#,
        user_id.0,
        org_id.0,
        role_id.0
    )
    .fetch_one(pool)
    .await
}

/// List all roles for a user in an organization
pub async fn list_roles_for_user(
    pool: &PgPool,
    user_id: UserId,
    org_id: OrganizationId,
) -> Result<Vec<Role>, sqlx::Error> {
    sqlx::query_as!(
        Role,
        r#"
        SELECT
            r.id as "id: RoleId",
            r.name,
            r.created_at as "created_at!"
        FROM roles r
        JOIN user_role_assignments ura ON ura.role_id = r.id
        WHERE ura.user_id = $1 AND ura.org_id = $2
        "#,
        user_id.0,
        org_id.0
    )
    .fetch_all(pool)
    .await
}

/// Get effective permissions for a user in an organization
/// This retrieves all unique permission keys from all roles assigned to the user in this org
pub async fn get_effective_permissions(
    pool: &PgPool,
    user_id: UserId,
    org_id: OrganizationId,
) -> Result<HashSet<String>, sqlx::Error> {
    let perms = sqlx::query_as!(
        EffectivePermission,
        r#"
        SELECT DISTINCT p.key
        FROM permissions p
        JOIN role_permissions rp ON rp.permission_id = p.id
        JOIN user_role_assignments ura ON ura.role_id = rp.role_id
        WHERE ura.user_id = $1 AND ura.org_id = $2
        "#,
        user_id.0,
        org_id.0
    )
    .fetch_all(pool)
    .await?;

    Ok(perms.into_iter().map(|p| p.key).collect())
}

/// Get role by name (helper for seeding/testing)
pub async fn get_role_by_name(pool: &PgPool, name: &str) -> Result<Option<Role>, sqlx::Error> {
    sqlx::query_as!(
        Role,
        r#"
        SELECT
            id as "id: RoleId",
            name,
            created_at as "created_at!"
        FROM roles
        WHERE name = $1
        "#,
        name
    )
    .fetch_optional(pool)
    .await
}

/// Get permission by key (helper)
pub async fn get_permission_by_key(
    pool: &PgPool,
    key: &str,
) -> Result<Option<Permission>, sqlx::Error> {
    sqlx::query_as!(
        Permission,
        r#"
        SELECT
            id as "id: PermissionId",
            key,
            description,
            created_at as "created_at!"
        FROM permissions
        WHERE key = $1
        "#,
        key
    )
    .fetch_optional(pool)
    .await
}

/// List all roles
pub async fn list_roles(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Role>, i64), sqlx::Error> {
    let limit = limit.unwrap_or(20);
    let offset = offset.unwrap_or(0);

    let count_result = sqlx::query!("SELECT count(*) as count FROM roles")
        .fetch_one(pool)
        .await?;

    let roles = sqlx::query_as!(
        Role,
        r#"
        SELECT
            id as "id: RoleId",
            name,
            created_at as "created_at!"
        FROM roles
        ORDER BY name ASC
        LIMIT $1 OFFSET $2
        "#,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((roles, count_result.count.unwrap_or(0)))
}

/// Get role by ID
pub async fn get_role(pool: &PgPool, id: RoleId) -> Result<Option<Role>, sqlx::Error> {
    sqlx::query_as!(
        Role,
        r#"
        SELECT
            id as "id: RoleId",
            name,
            created_at as "created_at!"
        FROM roles
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

/// List all permissions
pub async fn list_permissions(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Permission>, i64), sqlx::Error> {
    let limit = limit.unwrap_or(20);
    let offset = offset.unwrap_or(0);

    let count_result = sqlx::query!("SELECT count(*) as count FROM permissions")
        .fetch_one(pool)
        .await?;

    let perms = sqlx::query_as!(
        Permission,
        r#"
        SELECT
            id as "id: PermissionId",
            key,
            description,
            created_at as "created_at!"
        FROM permissions
        ORDER BY key ASC
        LIMIT $1 OFFSET $2
        "#,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((perms, count_result.count.unwrap_or(0)))
}

/// Get permission by ID
pub async fn get_permission(
    pool: &PgPool,
    id: PermissionId,
) -> Result<Option<Permission>, sqlx::Error> {
    sqlx::query_as!(
        Permission,
        r#"
        SELECT
            id as "id: PermissionId",
            key,
            description,
            created_at as "created_at!"
        FROM permissions
        WHERE id = $1
        "#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

/// List permissions for a role
pub async fn list_role_permissions(
    pool: &PgPool,
    role_id: RoleId,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Permission>, i64), sqlx::Error> {
    let limit = limit.unwrap_or(20);
    let offset = offset.unwrap_or(0);

    let count_result = sqlx::query!(
        "SELECT count(*) as count FROM role_permissions WHERE role_id = $1",
        role_id.0
    )
    .fetch_one(pool)
    .await?;

    let perms = sqlx::query_as!(
        Permission,
        r#"
        SELECT
            p.id as "id: PermissionId",
            p.key,
            p.description,
            p.created_at as "created_at!"
        FROM permissions p
        JOIN role_permissions rp ON rp.permission_id = p.id
        WHERE rp.role_id = $1
        ORDER BY p.key ASC
        LIMIT $2 OFFSET $3
        "#,
        role_id.0,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((perms, count_result.count.unwrap_or(0)))
}

/// Detach a permission from a role
pub async fn detach_permission_from_role(
    pool: &PgPool,
    role_id: RoleId,
    permission_id: PermissionId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        DELETE FROM role_permissions
        WHERE role_id = $1 AND permission_id = $2
        "#,
        role_id.0,
        permission_id.0
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Unassign a role from a user in an organization
pub async fn unassign_role_from_user(
    pool: &PgPool,
    role_id: RoleId,
    user_id: UserId,
    org_id: OrganizationId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        DELETE FROM user_role_assignments
        WHERE user_id = $1 AND org_id = $2 AND role_id = $3
        "#,
        user_id.0,
        org_id.0,
        role_id.0
    )
    .execute(pool)
    .await?;
    Ok(())
}
