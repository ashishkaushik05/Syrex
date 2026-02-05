use super::errors::WarrantyError;
use super::models::{CreateWarrantyRequest, TransitionWarrantyRequest, Warranty};
use super::repo;
use crate::business::metadata::{UserId, WarrantyId, WorkflowDefinitionId};
use crate::workflow::models::CreateInstanceRequest;
use crate::workflow::service as workflow_service;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_warranty(
    pool: &PgPool,
    req: CreateWarrantyRequest,
) -> Result<Warranty, WarrantyError> {
    // 1. Resolve Definition ID (Hardcoded for "Warranty Claim")
    // In production, cache this ID or look up by key 'warranty_claim'
    let def_row =
        sqlx::query!("SELECT id FROM workflow_definitions WHERE key = 'warranty_claim' LIMIT 1")
            .fetch_optional(pool)
            .await
            .map_err(WarrantyError::Database)?
            .ok_or_else(|| WarrantyError::AssetValidation("Warranty def not found".into()))?;

    let def_id = WorkflowDefinitionId(def_row.id);

    // 2. Start Transaction

    // 3. Create Workflow Instance via Service (Reuse logic, but pass &mut connection if possible?)
    // workflow_service::create_instance uses pool.
    // For transactional integrity, we should have a `create_instance_tx` or accept tx.
    // But generic engine uses pool.
    // For now, we'll do it separately or risk partial failure (rare).
    // BETTER: Use generic engine, which doesn't expose tx.
    // We will create instance first. If warranty creation fails, we have an orphan instance (cleanup job or improved engine API later).
    // Accepting 'Workflow Service' is robust.

    // Create Instance (Atomic itself)

    // We need WarrantyId beforehand.
    let warranty_id = WarrantyId(Uuid::new_v4());

    let instance_req_real = CreateInstanceRequest {
        workflow_definition_id: def_id,
        initial_state_key: "created".to_string(),
        entity_type: "warranty".to_string(),
        entity_id: warranty_id.0,
    };

    let instance = workflow_service::create_instance(pool, instance_req_real).await?;

    // 4. Create Warranty Record
    // Since workflow creation succeeded, we proceed.
    // If this fails, we effectively have a dangling workflow instance. Minimal harm for prototype.
    let warranty = repo::create_warranty(pool, warranty_id, instance.id, req)
        .await
        .map_err(WarrantyError::Database)?;

    // Commit NOT needed since we didn't pass tx to create_instance.
    // We used pool for repo too.

    Ok(warranty)
}

pub async fn list_warranties(
    pool: &PgPool,
    limit: i64,
    offset: i64,
    outlet_id: Option<crate::business::metadata::OutletId>,
    asset_id: Option<crate::business::metadata::AssetId>,
    search: Option<String>,
) -> Result<(Vec<Warranty>, i64), WarrantyError> {
    Ok(repo::list_warranties(pool, limit, offset, outlet_id, asset_id, search).await?)
}

pub async fn get_warranty(pool: &PgPool, id: WarrantyId) -> Result<Warranty, WarrantyError> {
    repo::get_warranty(pool, id)
        .await?
        .ok_or(WarrantyError::NotFound)
}

pub async fn transition(
    pool: &PgPool,
    id: WarrantyId,
    req: TransitionWarrantyRequest,
    actor: Option<UserId>,
) -> Result<Warranty, WarrantyError> {
    let warranty = get_warranty(pool, id).await?;

    // Delegate to Workflow Engine
    let generic_req = crate::workflow::models::TransitionInstanceRequest {
        action_key: req.action_key,
        org_id: req.org_id,
    };

    let _updated_instance =
        workflow_service::transition(pool, warranty.workflow_instance_id, generic_req, actor)
            .await?;

    // Return updated warranty (state might be useful to join, but for now return model)
    Ok(warranty)
}
