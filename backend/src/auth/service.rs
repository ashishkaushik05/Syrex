use super::errors::AuthError;
use super::models::{
    AuthMeResponse, NewUser, Session, UpdateProfileRequest, User, UserOrgSummary, UserProfile,
};
use super::repo;
use crate::business::metadata::{OrganizationId, UserId};
use crate::{iam, org};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use chrono::{Duration, Utc};
use secrecy::ExposeSecret;
use sqlx::PgPool;
use uuid::Uuid;

const SESSION_LENGTH_DAYS: i64 = 7;

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AuthError::HashError(e.to_string()))
}

fn verify_password(password: &str, password_hash: &str) -> bool {
    let argon2 = Argon2::default();
    let parsed_hash = match PasswordHash::new(password_hash) {
        Ok(h) => h,
        Err(_) => return false,
    };
    argon2
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

fn generate_session_token() -> Uuid {
    Uuid::new_v4()
}

pub async fn register_user(pool: &PgPool, new_user: NewUser) -> Result<User, AuthError> {
    let password_hash = hash_password(&new_user.password)?;
    repo::create_user(pool, &new_user.phone, &password_hash).await
}

pub async fn login(
    pool: &PgPool,
    phone: Option<String>,
    email: Option<String>,
    password: &str,
) -> Result<Session, AuthError> {
    let user_result = if let Some(p) = phone {
        repo::get_user_by_phone(pool, &p).await?
    } else if let Some(e) = email {
        repo::get_user_by_email(pool, &e).await?
    } else {
        return Err(AuthError::InvalidCredentials);
    };

    let (user, stored_hash) = user_result.ok_or(AuthError::InvalidCredentials)?;

    if !verify_password(password, stored_hash.expose_secret()) {
        return Err(AuthError::InvalidCredentials);
    }

    if user.status != "active" {
        return Err(AuthError::InvalidCredentials); // Or explicit suspended error
    }

    // 1. Session Max Limit: Keep max 4 existing sessions for this user (5th will be created)
    // This allows concurrent logins (e.g., mobile + desktop) but prevents infinite sessions
    repo::prune_user_sessions(pool, user.id, 4).await?;

    let token = generate_session_token();
    let expires_at = Utc::now() + Duration::days(SESSION_LENGTH_DAYS);

    repo::create_session(pool, user.id, token, expires_at).await
}

pub async fn cleanup_sessions(pool: &PgPool) -> Result<(), AuthError> {
    let count = repo::delete_expired_sessions(pool).await?;
    if count > 0 {
        tracing::info!("Cleaned up {} expired sessions", count);
    }
    Ok(())
}

pub async fn verify_session(
    pool: &PgPool,
    token: &str,
) -> Result<Option<(Session, User)>, AuthError> {
    let token_uuid = Uuid::parse_str(token).map_err(|_| AuthError::InvalidSession)?;
    repo::get_session(pool, token_uuid).await
}

pub async fn list_sessions(pool: &PgPool, user_id: Uuid) -> Result<Vec<Session>, AuthError> {
    repo::list_sessions_by_user(pool, user_id).await
}

pub async fn renew_session(pool: &PgPool, token: &str) -> Result<Session, AuthError> {
    let token_uuid = Uuid::parse_str(token).map_err(|_| AuthError::InvalidSession)?;
    let new_expiry = Utc::now() + Duration::days(SESSION_LENGTH_DAYS);
    repo::renew_session(pool, token_uuid, new_expiry).await
}

pub async fn revoke_session(pool: &PgPool, token: &str) -> Result<(), AuthError> {
    let token_uuid = Uuid::parse_str(token).map_err(|_| AuthError::InvalidSession)?;
    repo::delete_session(pool, token_uuid).await
}

pub async fn logout(pool: &PgPool, token: &str) -> Result<(), AuthError> {
    let token_uuid = Uuid::parse_str(token).map_err(|_| AuthError::InvalidSession)?;
    repo::delete_session(pool, token_uuid).await
}
pub async fn get_profile(pool: &PgPool, user_id: Uuid) -> Result<UserProfile, AuthError> {
    let user = repo::get_user_by_id(pool, user_id)
        .await?
        .ok_or(AuthError::InvalidCredentials)?; // Or a Not Found error, but creds usually implies user context
    Ok(user.into())
}

pub async fn get_full_profile(pool: &PgPool, user_id: Uuid) -> Result<AuthMeResponse, AuthError> {
    // 1. Get basic user profile
    let user_profile = get_profile(pool, user_id).await?;

    let uid = UserId(user_id);

    // 2. Batch query: Get all organizations for user
    let orgs = org::repo::list_orgs_for_user(pool, user_id)
        .await
        .map_err(AuthError::DatabaseError)?;

    // 3. Batch query: Get all roles across all orgs (1 query instead of N)
    let all_roles = iam::repo::get_all_roles_for_user(pool, uid)
        .await
        .map_err(AuthError::DatabaseError)?;

    // 4. Batch query: Get all permissions across all orgs (1 query instead of N)
    let all_permissions = iam::repo::get_all_permissions_for_user(pool, uid)
        .await
        .map_err(AuthError::DatabaseError)?;

    // 5. Group roles by org_id in memory
    let mut roles_by_org: std::collections::HashMap<OrganizationId, Vec<String>> =
        std::collections::HashMap::new();
    for (org_id, role) in all_roles {
        roles_by_org.entry(org_id).or_default().push(role.name);
    }

    // 6. Build response by combining org data with roles and permissions
    let mut user_org_summaries = Vec::new();
    for org in orgs {
        let org_id = OrganizationId(org.id.0);

        let role_names = roles_by_org.get(&org_id).cloned().unwrap_or_default();

        let mut perm_list: Vec<String> = all_permissions
            .get(&org_id)
            .map(|set| set.iter().map(|pk| pk.to_string()).collect())
            .unwrap_or_default();
        perm_list.sort();

        user_org_summaries.push(UserOrgSummary {
            id: org.id.0,
            name: org.name,
            roles: role_names,
            permissions: perm_list,
        });
    }

    Ok(AuthMeResponse {
        user: user_profile,
        organizations: user_org_summaries,
    })
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: Uuid,
    req: UpdateProfileRequest,
) -> Result<UserProfile, AuthError> {
    // 1. Fetch current user to manage partial updates
    let current_user = repo::get_user_by_id(pool, user_id)
        .await?
        .ok_or(AuthError::InvalidCredentials)?;

    // 2. Merge changes
    // If req field is Some, use it. Else use current.
    let name = req.name.or(current_user.name);
    let email = req.email.or(current_user.email);
    let avatar_url = req.avatar_url.or(current_user.avatar_url);

    // 3. Update DB
    let updated_user = repo::update_user_profile(pool, user_id, name, email, avatar_url).await?;

    Ok(updated_user.into())
}

/// List users with search and pagination
pub async fn list_users(
    pool: &PgPool,
    search: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<User>, i64), AuthError> {
    let limit = limit.unwrap_or(20).min(100);
    let offset = offset.unwrap_or(0);

    repo::list_users(pool, search.as_deref(), limit, offset).await
}

/// Get user by ID (admin operation)
pub async fn get_user_by_id(pool: &PgPool, user_id: Uuid) -> Result<User, AuthError> {
    repo::get_user_by_id(pool, user_id)
        .await?
        .ok_or(AuthError::InvalidCredentials)
}

/// Admin update user (can update status)
pub async fn update_user_admin(
    pool: &PgPool,
    user_id: Uuid,
    name: Option<String>,
    email: Option<String>,
    avatar_url: Option<String>,
    status: Option<String>,
) -> Result<User, AuthError> {
    repo::update_user_admin(pool, user_id, name, email, avatar_url, status).await
}

/// Delete user (soft delete)
pub async fn delete_user(pool: &PgPool, user_id: Uuid) -> Result<(), AuthError> {
    repo::delete_user(pool, user_id).await
}

pub async fn batch_assign_users(
    pool: &PgPool,
    req: crate::auth::models::BatchAssignRequest,
) -> Result<(), AuthError> {
    let mut tx = pool.begin().await.map_err(AuthError::DatabaseError)?;

    for user_id in req.user_ids {
        // 1. Assign user to organization
        crate::org::repo::assign_user(
            &mut *tx,
            user_id,
            crate::business::metadata::OrganizationId(req.target_org_id),
        )
        .await
        .map_err(AuthError::DatabaseError)?;

        // 2. Assign roles
        for role_id in &req.role_ids {
            crate::iam::repo::assign_role_to_user(
                &mut *tx,
                crate::business::metadata::RoleId(*role_id),
                crate::business::metadata::UserId(user_id),
                crate::business::metadata::OrganizationId(req.target_org_id),
            )
            .await
            .map_err(AuthError::DatabaseError)?;
        }
    }

    tx.commit().await.map_err(AuthError::DatabaseError)?;
    Ok(())
}
