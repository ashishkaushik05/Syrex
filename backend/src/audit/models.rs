use crate::business::metadata::{AuditEntityType, AuditId, OrganizationId, UserId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: AuditId,
    pub user_id: Option<UserId>,
    pub org_id: Option<OrganizationId>,

    #[serde(rename = "type")]
    pub entity_type: AuditEntityType,
    pub entity_id: Uuid,

    pub action: String,

    pub old_data: Option<serde_json::Value>,
    pub new_data: Option<serde_json::Value>,

    pub created_at: DateTime<Utc>,
}
