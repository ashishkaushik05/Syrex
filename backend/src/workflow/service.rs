use super::engine;
use super::errors::WorkflowError;
use super::models::*;
use super::repo;
use crate::business::metadata::{
    OrganizationId, UserId, WorkflowDefinitionId, WorkflowInstanceId, WorkflowStateId,
    WorkflowTransitionId,
};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_definition(
    pool: &PgPool,
    req: CreateDefinitionRequest,
) -> Result<WorkflowDefinition, WorkflowError> {
    let id = WorkflowDefinitionId(Uuid::new_v4());
    Ok(repo::create_definition(pool, id, req).await?)
}

pub async fn add_state(
    pool: &PgPool,
    def_id: WorkflowDefinitionId,
    req: AddStateRequest,
) -> Result<WorkflowState, WorkflowError> {
    let id = WorkflowStateId(Uuid::new_v4());
    Ok(repo::add_state(pool, id, def_id, req).await?)
}

pub async fn add_transition(
    pool: &PgPool,
    def_id: WorkflowDefinitionId,
    req: AddTransitionRequest,
) -> Result<WorkflowTransition, WorkflowError> {
    let id = WorkflowTransitionId(Uuid::new_v4());
    Ok(repo::add_transition(pool, id, def_id, req).await?)
}

pub async fn create_instance(
    pool: &PgPool,
    req: CreateInstanceRequest,
) -> Result<WorkflowInstance, WorkflowError> {
    // Resolve start state by key
    let state = repo::get_state_by_key(pool, req.workflow_definition_id, &req.initial_state_key)
        .await?
        .ok_or(WorkflowError::StateNotFound)?;

    let id = WorkflowInstanceId(Uuid::new_v4());
    Ok(repo::create_instance(pool, id, state.id, req).await?)
}

pub async fn transition(
    pool: &PgPool,
    id: WorkflowInstanceId,
    req: TransitionInstanceRequest,
    actor: Option<UserId>,
) -> Result<WorkflowInstance, WorkflowError> {
    let org_id = req.org_id.map(OrganizationId);
    engine::transition(pool, id, &req.action_key, actor, org_id).await
}

pub async fn transition_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    pool: &PgPool,
    id: WorkflowInstanceId,
    req: TransitionInstanceRequest,
    actor: Option<UserId>,
) -> Result<WorkflowInstance, WorkflowError> {
    let org_id = req.org_id.map(OrganizationId);
    engine::transition_tx(tx, pool, id, &req.action_key, actor, org_id).await
}

pub async fn list_definitions(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<WorkflowDefinition>, i64), WorkflowError> {
    repo::list_definitions(pool, limit, offset)
        .await
        .map_err(WorkflowError::Database)
}

pub async fn get_definition(
    pool: &PgPool,
    id: WorkflowDefinitionId,
) -> Result<Option<WorkflowDefinition>, WorkflowError> {
    repo::get_definition(pool, id)
        .await
        .map_err(WorkflowError::Database)
}

pub async fn delete_definition(
    pool: &PgPool,
    id: WorkflowDefinitionId,
) -> Result<(), WorkflowError> {
    repo::delete_definition(pool, id)
        .await
        .map_err(WorkflowError::Database)
}

pub async fn list_states(
    pool: &PgPool,
    def_id: WorkflowDefinitionId,
) -> Result<Vec<WorkflowState>, WorkflowError> {
    repo::list_states(pool, def_id)
        .await
        .map_err(WorkflowError::Database)
}

pub async fn list_transitions(
    pool: &PgPool,
    def_id: WorkflowDefinitionId,
) -> Result<Vec<WorkflowTransition>, WorkflowError> {
    repo::list_transitions(pool, def_id)
        .await
        .map_err(WorkflowError::Database)
}

pub async fn list_instances(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<WorkflowInstance>, i64), WorkflowError> {
    repo::list_instances(pool, limit, offset)
        .await
        .map_err(WorkflowError::Database)
}

pub async fn get_instance(
    pool: &PgPool,
    id: WorkflowInstanceId,
) -> Result<Option<WorkflowInstance>, WorkflowError> {
    repo::get_instance(pool, id)
        .await
        .map_err(WorkflowError::Database)
}

pub async fn list_history(
    pool: &PgPool,
    instance_id: WorkflowInstanceId,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<WorkflowInstanceHistory>, i64), WorkflowError> {
    repo::list_history(pool, instance_id, limit, offset)
        .await
        .map_err(WorkflowError::Database)
}
