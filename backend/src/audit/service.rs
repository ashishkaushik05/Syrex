use super::models::AuditLog;
use super::repo;
use crate::business::metadata::{AuditEntityType, AuditId, OrganizationId, UserId};
use chrono::Utc;
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

#[allow(clippy::too_many_arguments)]
pub async fn record<T: Serialize>(
    pool: &PgPool,
    user_id: Option<UserId>,
    org_id: Option<OrganizationId>,
    entity_type: AuditEntityType,
    entity_id: Uuid,
    action: &str,
    old: Option<&T>,
    new: Option<&T>,
) -> Result<AuditLog, sqlx::Error> {
    let old_data = old.and_then(|v| serde_json::to_value(v).ok());
    let new_data = new.and_then(|v| serde_json::to_value(v).ok());

    let log = AuditLog {
        id: AuditId(Uuid::new_v4()),
        user_id,
        org_id,
        entity_type,
        entity_id,
        action: action.to_string(),
        old_data,
        new_data,
        created_at: Utc::now(),
    };

    repo::insert_audit(pool, log).await
}

// Pass-throughs for read operations
// Pass-throughs for read operations
pub async fn list_by_entity(
    pool: &PgPool,
    entity_type: AuditEntityType,
    entity_id: Uuid,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<crate::common::models::PaginatedResponse<AuditLog>, sqlx::Error> {
    let limit_val = limit.unwrap_or(20);
    let offset_val = offset.unwrap_or(0);
    let (data, total) =
        repo::list_by_entity(pool, entity_type, entity_id, limit_val, offset_val).await?;

    Ok(crate::common::models::PaginatedResponse {
        data,
        pagination: crate::common::models::PaginationMeta {
            limit: limit_val,
            offset: offset_val,
            total,
        },
    })
}

pub async fn list_by_org(
    pool: &PgPool,
    org_id: OrganizationId,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<crate::common::models::PaginatedResponse<AuditLog>, sqlx::Error> {
    let limit_val = limit.unwrap_or(20);
    let offset_val = offset.unwrap_or(0);
    let (data, total) = repo::list_by_org(pool, org_id, limit_val, offset_val).await?;

    Ok(crate::common::models::PaginatedResponse {
        data,
        pagination: crate::common::models::PaginationMeta {
            limit: limit_val,
            offset: offset_val,
            total,
        },
    })
}

pub async fn list_by_user(
    pool: &PgPool,
    user_id: UserId,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<crate::common::models::PaginatedResponse<AuditLog>, sqlx::Error> {
    let limit_val = limit.unwrap_or(20);
    let offset_val = offset.unwrap_or(0);
    let (data, total) = repo::list_by_user(pool, user_id, limit_val, offset_val).await?;

    Ok(crate::common::models::PaginatedResponse {
        data,
        pagination: crate::common::models::PaginationMeta {
            limit: limit_val,
            offset: offset_val,
            total,
        },
    })
}
