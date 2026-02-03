use crate::business::metadata::{OrganizationId, PermissionId, RoleId, UserId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Strongly-typed permission keys
/// This enum ensures compile-time safety for permission checks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionKey {
    // Organization permissions
    #[serde(rename = "org:manage")]
    OrgManage,
    #[serde(rename = "org:view")]
    OrgView,

    // IAM permissions
    #[serde(rename = "iam:manage")]
    IamManage,
    #[serde(rename = "iam:view")]
    IamView,

    // Inventory/Asset permissions
    #[serde(rename = "assets:read")]
    AssetsRead,
    #[serde(rename = "assets:write")]
    AssetsWrite,
    #[serde(rename = "assets:delete")]
    AssetsDelete,

    // Product/Catalog permissions
    #[serde(rename = "catalog:read")]
    CatalogRead,
    #[serde(rename = "catalog:write")]
    CatalogWrite,
    #[serde(rename = "catalog:delete")]
    CatalogDelete,

    // Outlet permissions
    #[serde(rename = "outlet:read")]
    OutletRead,
    #[serde(rename = "outlet:write")]
    OutletWrite,
    #[serde(rename = "outlet:delete")]
    OutletDelete,

    // Complaint permissions
    #[serde(rename = "complaint:read")]
    ComplaintRead,
    #[serde(rename = "complaint:write")]
    ComplaintWrite,
    #[serde(rename = "complaint:delete")]
    ComplaintDelete,

    // Warranty permissions
    #[serde(rename = "warranty:read")]
    WarrantyRead,
    #[serde(rename = "warranty:write")]
    WarrantyWrite,

    // Attachment permissions
    #[serde(rename = "attachment:read")]
    AttachmentRead,
    #[serde(rename = "attachment:write")]
    AttachmentWrite,
    #[serde(rename = "attachment:delete")]
    AttachmentDelete,

    // Audit permissions
    #[serde(rename = "audit:view")]
    AuditView,

    // User management permissions
    #[serde(rename = "users:read")]
    UsersRead,
    #[serde(rename = "users:write")]
    UsersWrite,
    #[serde(rename = "users:delete")]
    UsersDelete,

    // Reporting permissions
    #[serde(rename = "reports:view")]
    ReportsView,
    #[serde(rename = "reports:export")]
    ReportsExport,

    // Workflow permissions
    #[serde(rename = "workflow:view")]
    WorkflowView,
    #[serde(rename = "workflow:manage")]
    WorkflowManage,
    #[serde(rename = "workflow:execute")]
    WorkflowExecute,
}

impl PermissionKey {
    /// Get the string representation of the permission
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OrgManage => "org:manage",
            Self::OrgView => "org:view",
            Self::IamManage => "iam:manage",
            Self::IamView => "iam:view",
            Self::AssetsRead => "assets:read",
            Self::AssetsWrite => "assets:write",
            Self::AssetsDelete => "assets:delete",
            Self::CatalogRead => "catalog:read",
            Self::CatalogWrite => "catalog:write",
            Self::CatalogDelete => "catalog:delete",
            Self::OutletRead => "outlet:read",
            Self::OutletWrite => "outlet:write",
            Self::OutletDelete => "outlet:delete",
            Self::ComplaintRead => "complaint:read",
            Self::ComplaintWrite => "complaint:write",
            Self::ComplaintDelete => "complaint:delete",
            Self::WarrantyRead => "warranty:read",
            Self::WarrantyWrite => "warranty:write",
            Self::AttachmentRead => "attachment:read",
            Self::AttachmentWrite => "attachment:write",
            Self::AttachmentDelete => "attachment:delete",
            Self::AuditView => "audit:view",
            Self::UsersRead => "users:read",
            Self::UsersWrite => "users:write",
            Self::UsersDelete => "users:delete",
            Self::ReportsView => "reports:view",
            Self::ReportsExport => "reports:export",
            Self::WorkflowView => "workflow:view",
            Self::WorkflowManage => "workflow:manage",
            Self::WorkflowExecute => "workflow:execute",
        }
    }
}

impl fmt::Display for PermissionKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for PermissionKey {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "org:manage" => Ok(Self::OrgManage),
            "org:view" => Ok(Self::OrgView),
            "iam:manage" => Ok(Self::IamManage),
            "iam:view" => Ok(Self::IamView),
            "assets:read" => Ok(Self::AssetsRead),
            "assets:write" => Ok(Self::AssetsWrite),
            "assets:delete" => Ok(Self::AssetsDelete),
            "catalog:read" => Ok(Self::CatalogRead),
            "catalog:write" => Ok(Self::CatalogWrite),
            "catalog:delete" => Ok(Self::CatalogDelete),
            "outlet:read" => Ok(Self::OutletRead),
            "outlet:write" => Ok(Self::OutletWrite),
            "outlet:delete" => Ok(Self::OutletDelete),
            "complaint:read" => Ok(Self::ComplaintRead),
            "complaint:write" => Ok(Self::ComplaintWrite),
            "complaint:delete" => Ok(Self::ComplaintDelete),
            "warranty:read" => Ok(Self::WarrantyRead),
            "warranty:write" => Ok(Self::WarrantyWrite),
            "attachment:read" => Ok(Self::AttachmentRead),
            "attachment:write" => Ok(Self::AttachmentWrite),
            "attachment:delete" => Ok(Self::AttachmentDelete),
            "audit:view" => Ok(Self::AuditView),
            "users:read" => Ok(Self::UsersRead),
            "users:write" => Ok(Self::UsersWrite),
            "users:delete" => Ok(Self::UsersDelete),
            "reports:view" => Ok(Self::ReportsView),
            "reports:export" => Ok(Self::ReportsExport),
            "workflow:view" => Ok(Self::WorkflowView),
            "workflow:manage" => Ok(Self::WorkflowManage),
            "workflow:execute" => Ok(Self::WorkflowExecute),
            _ => Err(format!("Unknown permission key: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Permission {
    pub id: PermissionId,
    pub key: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Role {
    pub id: RoleId,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRoleAssignment {
    pub user_id: UserId,
    pub org_id: OrganizationId,
    pub role_id: RoleId,
}

// DTOs

#[derive(Debug, Deserialize)]
pub struct CreateRoleRequest {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct AssignRoleRequest {
    pub user_id: UserId,
    pub role_id: RoleId,
}

#[derive(Debug, Deserialize)]
pub struct CreatePermissionRequest {
    pub key: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EffectivePermission {
    pub key: String,
}
