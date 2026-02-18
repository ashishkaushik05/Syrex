use crate::auth::models::UserProfile;

/// Organization hierarchy node with manager details
#[derive(Debug, Serialize)]
pub struct OrgHierarchyNode {
    #[serde(flatten)]
    pub org: Organization,
    pub manager: Option<UserProfile>,
}
