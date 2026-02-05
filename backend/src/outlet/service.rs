use super::errors::OutletError;
use super::models::{CreateOutletRequest, Outlet, UpdateOutletRequest};
use super::repo;
use crate::business::metadata::OutletId;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_outlet(pool: &PgPool, req: CreateOutletRequest) -> Result<Outlet, OutletError> {
    // Validation
    if req.name.trim().is_empty() {
        return Err(OutletError::InvalidData("Name cannot be empty".to_string()));
    }

    if req.phone.trim().is_empty() {
        return Err(OutletError::InvalidData(
            "Phone cannot be empty".to_string(),
        ));
    }

    let id = OutletId(Uuid::new_v4());
    Ok(repo::create_outlet(pool, id, req).await?)
}

pub async fn get_outlet(pool: &PgPool, id: OutletId) -> Result<Option<Outlet>, OutletError> {
    Ok(repo::get_outlet(pool, id).await?)
}

pub async fn list_outlets(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
    include_deleted: bool,
    search: Option<String>,
) -> Result<(Vec<Outlet>, i64), OutletError> {
    Ok(repo::list_outlets(pool, limit, offset, include_deleted, search).await?)
}

pub async fn restore_outlet(pool: &PgPool, id: OutletId) -> Result<(), OutletError> {
    Ok(repo::restore_outlet(pool, id).await?)
}

pub async fn update_outlet(
    pool: &PgPool,
    id: OutletId,
    req: UpdateOutletRequest,
) -> Result<Outlet, OutletError> {
    // Validation
    if let Some(ref name) = req.name {
        if name.trim().is_empty() {
            return Err(OutletError::InvalidData("Name cannot be empty".to_string()));
        }
    }

    if let Some(ref phone) = req.phone {
        if phone.trim().is_empty() {
            return Err(OutletError::InvalidData(
                "Phone cannot be empty".to_string(),
            ));
        }
    }

    Ok(repo::update_outlet(pool, id, req).await?)
}

pub async fn delete_outlet(pool: &PgPool, id: OutletId) -> Result<(), OutletError> {
    Ok(repo::delete_outlet(pool, id).await?)
}
