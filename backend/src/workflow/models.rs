use crate::business::metadata::{
    WorkflowDefinitionId, WorkflowInstanceId, WorkflowStateId, WorkflowTransitionId,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WorkflowDefinition {
    pub id: WorkflowDefinitionId,
    pub key: String,
    pub version: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WorkflowState {
    pub id: WorkflowStateId,
    pub workflow_definition_id: WorkflowDefinitionId,
    pub key: String,
    pub is_terminal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WorkflowTransition {
    pub id: WorkflowTransitionId,
    pub workflow_definition_id: WorkflowDefinitionId,
    pub from_state_id: WorkflowStateId,
    pub to_state_id: WorkflowStateId,
    pub action_key: String,
    pub permission_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WorkflowInstance {
    pub id: WorkflowInstanceId,
    pub workflow_definition_id: WorkflowDefinitionId,
    pub current_state_id: WorkflowStateId,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WorkflowInstanceHistory {
    pub id: Uuid,
    pub workflow_instance_id: WorkflowInstanceId,
    pub from_state_id: WorkflowStateId,
    pub to_state_id: WorkflowStateId,
    pub action_key: String,
    pub actor_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

// Request structs
#[derive(Deserialize)]
pub struct CreateDefinitionRequest {
    pub key: String,
    pub version: i32,
}

#[derive(Deserialize)]
pub struct AddStateRequest {
    pub key: String,
    pub is_terminal: bool,
}

#[derive(Deserialize)]
pub struct AddTransitionRequest {
    pub from_state_id: WorkflowStateId,
    pub to_state_id: WorkflowStateId,
    pub action_key: String,
    pub permission_key: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateInstanceRequest {
    pub workflow_definition_id: WorkflowDefinitionId,
    pub initial_state_key: String,
    pub entity_type: String,
    pub entity_id: Uuid,
}

#[derive(Deserialize)]
pub struct TransitionInstanceRequest {
    pub action_key: String,
    pub org_id: Option<Uuid>,
}
