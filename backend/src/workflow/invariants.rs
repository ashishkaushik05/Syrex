use super::errors::WorkflowError;
use super::models::WorkflowInstance;
use sqlx::PgPool;
use tracing::warn;

pub async fn check_transition_invariants(
    pool: &PgPool,
    instance: &WorkflowInstance,
    action_key: &str,
    def_key: &str,
) -> Result<(), WorkflowError> {
    if let ("warranty_claim", "approve") = (def_key, action_key) {
        // Invariant: Warranty must have a test_report (proof) to be approved.
        // We query the warranty table directly.
        // Note: We use raw sql to avoid dependency on warranty module models.
        let has_report = sqlx::query_scalar!(
            r#"
            SELECT (test_report IS NOT NULL) as has_report
                FROM warranties 
                WHERE workflow_instance_id = $1
            "#,
            instance.id.0
        )
        .fetch_optional(pool)
        .await
        .map_err(WorkflowError::Database)?
        .flatten()
        .unwrap_or(false);

        if !has_report {
            let inst_id = instance.id;
            warn!(
                "Invariant failed: Warranty approval requires test report. Instance: {:?}, Action: {}",
                inst_id, action_key
            );
            return Err(WorkflowError::InvalidTransition(
                "Cannot approve warranty without a test report (proof required).".to_string(),
            ));
        }
    }

    Ok(())
}
