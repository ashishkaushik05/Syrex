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

    if let Some(org_id) = req.org_id {
        if repo::check_outlet_name_exists(pool, org_id, &req.name).await? {
            return Err(OutletError::InvalidData(format!(
                "Outlet with name '{}' already exists in this organization",
                req.name
            )));
        }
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
    if req.name.as_ref().is_some_and(|name| name.trim().is_empty()) {
        return Err(OutletError::InvalidData("Name cannot be empty".to_string()));
    }

    if req
        .phone
        .as_ref()
        .is_some_and(|phone| phone.trim().is_empty())
    {
        return Err(OutletError::InvalidData(
            "Phone cannot be empty".to_string(),
        ));
    }

    // Check for duplicates if name is being updated
    if let Some(name) = &req.name {
        // We need to fetch the current outlet to get the org_id
        let current_outlet = repo::get_outlet(pool, id)
            .await?
            .ok_or(OutletError::NotFound)?;

        if let Some(org_id) = current_outlet.org_id {
            if repo::check_outlet_name_exists_exclude_id(pool, org_id, name, id).await? {
                return Err(OutletError::InvalidData(format!(
                    "Outlet with name '{}' already exists in this organization",
                    name
                )));
            }
        }
    }

    Ok(repo::update_outlet(pool, id, req).await?)
}

pub async fn delete_outlet(pool: &PgPool, id: OutletId) -> Result<(), OutletError> {
    Ok(repo::delete_outlet(pool, id).await?)
}

pub async fn batch_update_outlets(
    pool: &PgPool,
    req: crate::outlet::models::BatchUpdateOutletRequest,
) -> Result<Vec<Outlet>, OutletError> {
    let mut tx = pool.begin().await.map_err(OutletError::Database)?;
    let mut updated_outlets = Vec::new();

    for id in req.outlet_ids {
        // Clone updates as we apply same updates to all
        let updated = repo::update_outlet(&mut *tx, id, req.updates.clone()).await?;
        updated_outlets.push(updated);
    }

    tx.commit().await.map_err(OutletError::Database)?;
    Ok(updated_outlets)
}
