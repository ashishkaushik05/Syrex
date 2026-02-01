use super::errors::WorkflowError;
use super::models::WorkflowInstance;
use super::repo;
use crate::business::metadata::WorkflowInstanceId;
use sqlx::PgPool;

/// Transitions a workflow instance to the next state based on the action.
pub async fn transition(
    pool: &PgPool,
    id: WorkflowInstanceId,
    action_key: &str,
) -> Result<WorkflowInstance, WorkflowError> {
    // 1. Start transaction
    let mut tx = pool.begin().await?;

    // 2. Fetch instance (locked)
    let instance = repo::get_instance_for_update(&mut tx, id)
        .await?
        .ok_or(WorkflowError::InstanceNotFound)?;

    // 3. Fetch current state
    let current_state = repo::get_state(&mut tx, instance.current_state_id)
        .await?
        .ok_or(WorkflowError::StateNotFound)?;

    // 4. Validate: Cannot transition from terminal state
    if current_state.is_terminal {
        return Err(WorkflowError::InvalidTransition(format!(
            "Cannot transition from terminal state '{}'",
            current_state.key
        )));
    }

    // 5. Lookup transition
    let transition = repo::find_transition(
        &mut tx,
        instance.workflow_definition_id,
        current_state.id,
        action_key,
    )
    .await?
    .ok_or_else(|| WorkflowError::InvalidTransition(action_key.to_string()))?;

    // 6. Update instance
    repo::update_instance_state(&mut tx, instance.id, transition.to_state_id).await?;

    // 7. Commit
    tx.commit().await?;

    // 8. Return updated instance
    let mut updated_instance = instance;
    updated_instance.current_state_id = transition.to_state_id;
    Ok(updated_instance)
}
