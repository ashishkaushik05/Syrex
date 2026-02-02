use super::models::*;
use crate::business::metadata::*;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub async fn create_definition(
    pool: &PgPool,
    id: WorkflowDefinitionId,
    req: CreateDefinitionRequest,
) -> Result<WorkflowDefinition, sqlx::Error> {
    sqlx::query_as!(
        WorkflowDefinition,
        r#"INSERT INTO workflow_definitions (id, key, version) VALUES ($1, $2, $3) RETURNING id as "id: _", key, version, created_at"#,
        id.0,
        req.key,
        req.version
    )
    .fetch_one(pool)
    .await
}

pub async fn add_state(
    pool: &PgPool,
    id: WorkflowStateId,
    def_id: WorkflowDefinitionId,
    req: AddStateRequest,
) -> Result<WorkflowState, sqlx::Error> {
    sqlx::query_as!(
        WorkflowState,
        r#"INSERT INTO workflow_states (id, workflow_definition_id, key, is_terminal) 
           VALUES ($1, $2, $3, $4) 
           RETURNING id as "id: _", workflow_definition_id as "workflow_definition_id: _", key, is_terminal"#,
        id.0,
        def_id.0,
        req.key,
        req.is_terminal
    )
    .fetch_one(pool)
    .await
}

pub async fn add_transition(
    pool: &PgPool,
    id: WorkflowTransitionId,
    def_id: WorkflowDefinitionId,
    req: AddTransitionRequest,
) -> Result<WorkflowTransition, sqlx::Error> {
    sqlx::query_as!(
        WorkflowTransition,
        r#"INSERT INTO workflow_transitions (id, workflow_definition_id, from_state_id, to_state_id, action_key, permission_key) 
           VALUES ($1, $2, $3, $4, $5, $6) 
           RETURNING id as "id: _", workflow_definition_id as "workflow_definition_id: _", from_state_id as "from_state_id: _", to_state_id as "to_state_id: _", action_key, permission_key"#,
        id.0,
        def_id.0,
        req.from_state_id.0,
        req.to_state_id.0,
        req.action_key,
        req.permission_key
    )
    .fetch_one(pool)
    .await
}

pub async fn create_instance(
    pool: &PgPool,
    id: WorkflowInstanceId,
    state_id: WorkflowStateId,
    req: CreateInstanceRequest,
) -> Result<WorkflowInstance, sqlx::Error> {
    sqlx::query_as!(
        WorkflowInstance,
        r#"INSERT INTO workflow_instances (id, workflow_definition_id, current_state_id, entity_type, entity_id) 
           VALUES ($1, $2, $3, $4, $5) 
           RETURNING id as "id: _", workflow_definition_id as "workflow_definition_id: _", current_state_id as "current_state_id: _", entity_type, entity_id, created_at as "created_at!""#,
        id.0,
        req.workflow_definition_id.0,
        state_id.0,
        req.entity_type,
        req.entity_id
    )
    .fetch_one(pool)
    .await
}

pub async fn get_instance_for_update(
    conn: &mut Transaction<'_, Postgres>,
    id: WorkflowInstanceId,
) -> Result<Option<WorkflowInstance>, sqlx::Error> {
    sqlx::query_as!(
        WorkflowInstance,
        r#"SELECT id as "id: _", workflow_definition_id as "workflow_definition_id: _", current_state_id as "current_state_id: _", entity_type, entity_id, created_at as "created_at!" 
           FROM workflow_instances WHERE id = $1 FOR UPDATE"#,
        id.0
    )
    .fetch_optional(&mut **conn)
    .await
}

pub async fn get_state(
    conn: &mut Transaction<'_, Postgres>,
    id: WorkflowStateId,
) -> Result<Option<WorkflowState>, sqlx::Error> {
    sqlx::query_as!(
        WorkflowState,
        r#"SELECT id as "id: _", workflow_definition_id as "workflow_definition_id: _", key, is_terminal 
           FROM workflow_states WHERE id = $1"#,
        id.0
    )
    .fetch_optional(&mut **conn)
    .await
}

pub async fn get_state_by_key(
    pool: &PgPool,
    def_id: WorkflowDefinitionId,
    key: &str,
) -> Result<Option<WorkflowState>, sqlx::Error> {
    sqlx::query_as!(
        WorkflowState,
        r#"SELECT id as "id: _", workflow_definition_id as "workflow_definition_id: _", key, is_terminal 
           FROM workflow_states WHERE workflow_definition_id = $1 AND key = $2"#,
        def_id.0,
        key
    )
    .fetch_optional(pool)
    .await
}

pub async fn find_transition(
    conn: &mut Transaction<'_, Postgres>,
    def_id: WorkflowDefinitionId,
    from_state_id: WorkflowStateId,
    action_key: &str,
) -> Result<Option<WorkflowTransition>, sqlx::Error> {
    sqlx::query_as!(
        WorkflowTransition,
        r#"SELECT id as "id: _", workflow_definition_id as "workflow_definition_id: _", from_state_id as "from_state_id: _", to_state_id as "to_state_id: _", action_key, permission_key
           FROM workflow_transitions WHERE workflow_definition_id = $1 AND from_state_id = $2 AND action_key = $3"#,
        def_id.0,
        from_state_id.0,
        action_key
    )
    .fetch_optional(&mut **conn)
    .await
}

pub async fn update_instance_state(
    conn: &mut Transaction<'_, Postgres>,
    id: WorkflowInstanceId,
    new_state_id: WorkflowStateId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE workflow_instances SET current_state_id = $1 WHERE id = $2",
        new_state_id.0,
        id.0
    )
    .execute(&mut **conn)
    .await?;
    Ok(())
}

pub async fn get_instance(
    pool: &PgPool,
    id: WorkflowInstanceId,
) -> Result<Option<WorkflowInstance>, sqlx::Error> {
    sqlx::query_as!(
        WorkflowInstance,
        r#"SELECT id as "id: _", workflow_definition_id as "workflow_definition_id: _", current_state_id as "current_state_id: _", entity_type, entity_id, created_at as "created_at!" 
           FROM workflow_instances WHERE id = $1"#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

pub async fn list_definitions(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<WorkflowDefinition>, i64), sqlx::Error> {
    let limit = limit.unwrap_or(20);
    let offset = offset.unwrap_or(0);

    let count_result = sqlx::query!("SELECT count(*) as count FROM workflow_definitions")
        .fetch_one(pool)
        .await?;

    let definitions = sqlx::query_as!(
        WorkflowDefinition,
        r#"SELECT id as "id: _", key, version, created_at as "created_at!" 
           FROM workflow_definitions 
           ORDER BY key, version DESC
           LIMIT $1 OFFSET $2"#,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((definitions, count_result.count.unwrap_or(0)))
}

pub async fn get_definition(
    pool: &PgPool,
    id: WorkflowDefinitionId,
) -> Result<Option<WorkflowDefinition>, sqlx::Error> {
    sqlx::query_as!(
        WorkflowDefinition,
        r#"SELECT id as "id: _", key, version, created_at as "created_at!" FROM workflow_definitions WHERE id = $1"#,
        id.0
    )
    .fetch_optional(pool)
    .await
}

pub async fn list_states(
    pool: &PgPool,
    def_id: WorkflowDefinitionId,
) -> Result<Vec<WorkflowState>, sqlx::Error> {
    sqlx::query_as!(
        WorkflowState,
        r#"SELECT id as "id: _", workflow_definition_id as "workflow_definition_id: _", key, is_terminal 
           FROM workflow_states WHERE workflow_definition_id = $1 ORDER BY key ASC"#,
        def_id.0
    )
    .fetch_all(pool)
    .await
}

pub async fn list_transitions(
    pool: &PgPool,
    def_id: WorkflowDefinitionId,
) -> Result<Vec<WorkflowTransition>, sqlx::Error> {
    sqlx::query_as!(
        WorkflowTransition,
        r#"SELECT id as "id: _", workflow_definition_id as "workflow_definition_id: _", from_state_id as "from_state_id: _", to_state_id as "to_state_id: _", action_key, permission_key
           FROM workflow_transitions WHERE workflow_definition_id = $1 ORDER BY action_key ASC"#,
        def_id.0
    )
    .fetch_all(pool)
    .await
}

pub async fn delete_definition(pool: &PgPool, id: WorkflowDefinitionId) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM workflow_definitions WHERE id = $1", id.0)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_instances(
    pool: &PgPool,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<WorkflowInstance>, i64), sqlx::Error> {
    let limit = limit.unwrap_or(20);
    let offset = offset.unwrap_or(0);

    let count_result = sqlx::query!("SELECT count(*) as count FROM workflow_instances")
        .fetch_one(pool)
        .await?;

    let instances = sqlx::query_as!(
        WorkflowInstance,
        r#"SELECT id as "id: _", workflow_definition_id as "workflow_definition_id: _", current_state_id as "current_state_id: _", entity_type, entity_id, created_at as "created_at!"
           FROM workflow_instances 
           ORDER BY created_at DESC
           LIMIT $1 OFFSET $2"#,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((instances, count_result.count.unwrap_or(0)))
}

pub async fn log_history(
    conn: &mut Transaction<'_, Postgres>,
    instance_id: WorkflowInstanceId,
    from_state_id: WorkflowStateId,
    to_state_id: WorkflowStateId,
    action_key: &str,
    actor_id: Option<UserId>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"INSERT INTO workflow_instance_history (id, workflow_instance_id, from_state_id, to_state_id, action_key, actor_id)
           VALUES ($1, $2, $3, $4, $5, $6)"#,
        Uuid::new_v4(),
        instance_id.0,
        from_state_id.0,
        to_state_id.0,
        action_key,
        actor_id.map(|id| id.0)
    )
    .execute(&mut **conn)
    .await?;
    Ok(())
}

pub async fn list_history(
    pool: &PgPool,
    instance_id: WorkflowInstanceId,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(Vec<WorkflowInstanceHistory>, i64), sqlx::Error> {
    let limit = limit.unwrap_or(20);
    let offset = offset.unwrap_or(0);

    let count_result = sqlx::query!(
        "SELECT count(*) as count FROM workflow_instance_history WHERE workflow_instance_id = $1",
        instance_id.0
    )
    .fetch_one(pool)
    .await?;

    let history = sqlx::query_as!(
        WorkflowInstanceHistory,
        r#"SELECT id, workflow_instance_id as "workflow_instance_id: _", from_state_id as "from_state_id: _", to_state_id as "to_state_id: _", action_key, actor_id, created_at
           FROM workflow_instance_history 
           WHERE workflow_instance_id = $1 
           ORDER BY created_at DESC
           LIMIT $2 OFFSET $3"#,
        instance_id.0,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok((history, count_result.count.unwrap_or(0)))
}
