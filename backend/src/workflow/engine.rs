use super::errors::WorkflowError;
use super::models::WorkflowInstance;
use super::repo;
use crate::business::metadata::{AuditEntityType, OrganizationId, UserId, WorkflowInstanceId};
use sqlx::PgPool;

/// Transitions a workflow instance to the next state based on the action.
///
/// Guaranteed to be transactional, permission-guarded, and audited.
pub async fn transition(
    pool: &PgPool,
    id: WorkflowInstanceId,
    action_key: &str,
    actor: Option<UserId>,
    org_id: Option<OrganizationId>,
) -> Result<WorkflowInstance, WorkflowError> {
    // 1. Start transaction
    let mut tx = pool.begin().await?;

    // 2. Fetch instance (locked)
    let instance = repo::get_instance_for_update(&mut tx, id)
        .await?
        .ok_or(WorkflowError::InstanceNotFound)?;

    let old_instance = instance.clone(); // Keep for audit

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

    // 6. IAM Check
    if let Some(perm_key) = &transition.permission_key {
        // Permission required -> Context required
        let user_id = actor.ok_or_else(|| {
            WorkflowError::Unauthorized("Anonymous transition not allowed".into())
        })?;
        let org_id = org_id
            .ok_or_else(|| WorkflowError::Unauthorized("Organization context required".into()))?;

        // Check permission (uses pool, separate connection, but safe)
        let allowed = crate::iam::service::can(pool, user_id, org_id, perm_key)
            .await
            .map_err(WorkflowError::Iam)?;

        if !allowed {
            return Err(WorkflowError::Forbidden(perm_key.clone()));
        }
    }

    // 7. Update instance
    repo::update_instance_state(&mut tx, instance.id, transition.to_state_id).await?;

    // 7.5 Log history
    repo::log_history(
        &mut tx,
        instance.id,
        current_state.id,
        transition.to_state_id,
        action_key,
        actor,
    )
    .await?;

    // 8. Commit state change
    tx.commit().await?;

    // 9. Audit (Best effort, post-commit)
    let mut new_instance = instance.clone();
    new_instance.current_state_id = transition.to_state_id;

    if let Err(e) = crate::audit::record(
        pool,
        actor,
        org_id,
        AuditEntityType::WorkflowInstance,
        instance.id.0,
        "transition",
        Some(&old_instance),
        Some(&new_instance),
    )
    .await
    {
        // We log error but don't fail the request as state is already committed.
        eprintln!("Failed to audit workflow transition: {:?}", e);
    }

    Ok(new_instance)
}
