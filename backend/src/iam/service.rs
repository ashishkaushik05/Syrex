use super::errors::IamError;
use super::models::{
    CreatePermissionRequest, CreateRoleRequest, Permission, Role, UserRoleAssignment,
};
use super::repo;
use crate::business::metadata::{OrganizationId, PermissionId, RoleId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

/// Check if a user has a specific permission within an organization
pub async fn can(
    pool: &PgPool,
    user_id: UserId,
    org_id: OrganizationId,
    permission_key: &str,
) -> Result<bool, IamError> {
    let perms = repo::get_effective_permissions(pool, user_id, org_id).await?;
    Ok(perms.contains(permission_key))
}

/// Create a new permission
pub async fn create_permission(
    pool: &PgPool,
    req: CreatePermissionRequest,
) -> Result<Permission, IamError> {
    let id = PermissionId(Uuid::new_v4());
    repo::create_permission(pool, id, req)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(err) if err.is_unique_violation() => {
                IamError::PermissionAlreadyExists
            }
            _ => IamError::Database(e),
        })
}

/// Create a new role
pub async fn create_role(pool: &PgPool, req: CreateRoleRequest) -> Result<Role, IamError> {
    let id = RoleId(Uuid::new_v4());
    repo::create_role(pool, id, req).await.map_err(|e| match e {
        sqlx::Error::Database(err) if err.is_unique_violation() => IamError::RoleAlreadyExists,
        _ => IamError::Database(e),
    })
}

/// Assign roles to a user
pub async fn assign_role(
    pool: &PgPool,
    user_id: UserId,
    org_id: OrganizationId,
    role_id: RoleId,
    operator_id: Option<UserId>,
) -> Result<UserRoleAssignment, IamError> {
    // Ideally we should check if user and org exist, but FK constraints handle safety.
    // For better error messages, we could check, but let's trust the DB for now to keep it minimal and pure.
    // If user/org doesn't exist, we'll get a ForeignKeyViolation.

    let assignment = repo::assign_role_to_user(pool, role_id, user_id, org_id)
        .await
        .map_err(IamError::Database)?;

    // Audit
    if let Err(e) = crate::audit::record(
        pool,
        operator_id,
        Some(org_id),
        crate::business::metadata::AuditEntityType::User,
        user_id.0,
        "role_assigned",
        None::<&UserRoleAssignment>, // No old data
        Some(&assignment),           // details of assignment
    )
    .await
    {
        return Err(IamError::Database(e));
    }

    Ok(assignment)
}

/// Helper to attach permission to role by key/name (for seeding/admin convenience)
pub async fn attach_permission_to_role_by_key(
    pool: &PgPool,
    role_name: &str,
    permission_key: &str,
) -> Result<(), IamError> {
    let role = repo::get_role_by_name(pool, role_name)
        .await?
        .ok_or(IamError::RoleNotFound)?;
    let perm = repo::get_permission_by_key(pool, permission_key)
        .await?
        .ok_or(IamError::PermissionNotFound)?;

    repo::attach_permission_to_role(pool, role.id, perm.id).await?;
    Ok(())
}

pub async fn list_roles(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Role>, i64), IamError> {
    repo::list_roles(pool, limit, offset)
        .await
        .map_err(IamError::Database)
}

pub async fn get_role(pool: &PgPool, id: RoleId) -> Result<Option<Role>, IamError> {
    repo::get_role(pool, id).await.map_err(IamError::Database)
}

pub async fn list_permissions(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Permission>, i64), IamError> {
    repo::list_permissions(pool, limit, offset)
        .await
        .map_err(IamError::Database)
}

pub async fn get_permission(
    pool: &PgPool,
    id: PermissionId,
) -> Result<Option<Permission>, IamError> {
    repo::get_permission(pool, id)
        .await
        .map_err(IamError::Database)
}

pub async fn list_role_permissions(
    pool: &PgPool,
    role_id: RoleId,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<Permission>, i64), IamError> {
    repo::list_role_permissions(pool, role_id, limit, offset)
        .await
        .map_err(IamError::Database)
}

pub async fn attach_permission_to_role(
    pool: &PgPool,
    role_id: RoleId,
    permission_id: PermissionId,
) -> Result<(), IamError> {
    repo::attach_permission_to_role(pool, role_id, permission_id)
        .await
        .map_err(IamError::Database)
}

pub async fn detach_permission_from_role(
    pool: &PgPool,
    role_id: RoleId,
    permission_id: PermissionId,
) -> Result<(), IamError> {
    repo::detach_permission_from_role(pool, role_id, permission_id)
        .await
        .map_err(IamError::Database)
}

pub async fn unassign_role(
    pool: &PgPool,
    role_id: RoleId,
    user_id: UserId,
    org_id: OrganizationId,
) -> Result<(), IamError> {
    repo::unassign_role_from_user(pool, role_id, user_id, org_id)
        .await
        .map_err(IamError::Database)
}
