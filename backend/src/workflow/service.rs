use super::engine;
use super::errors::WorkflowError;
use super::models::*;
use super::repo;
use crate::business::metadata::{
    WorkflowDefinitionId, WorkflowInstanceId, WorkflowStateId, WorkflowTransitionId,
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
) -> Result<WorkflowInstance, WorkflowError> {
    engine::transition(pool, id, &req.action_key).await
}
