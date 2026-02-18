use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Macro to implement sqlx traits for Enums stored as TEXT (via Serde)
macro_rules! impl_sqlx_enum_as_text {
    ($t:ty) => {
        impl sqlx::Type<sqlx::Postgres> for $t {
            fn type_info() -> sqlx::postgres::PgTypeInfo {
                <String as sqlx::Type<sqlx::Postgres>>::type_info()
            }
        }

        impl<'q> sqlx::Encode<'q, sqlx::Postgres> for $t {
            fn encode_by_ref(
                &self,
                buf: &mut sqlx::postgres::PgArgumentBuffer,
            ) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Send + Sync + 'static>>
            {
                let s = serde_json::to_string(self)
                    .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
                let s = s.trim_matches('"');
                <String as sqlx::Encode<sqlx::Postgres>>::encode_by_ref(&s.to_string(), buf)
            }
        }

        impl<'r> sqlx::Decode<'r, sqlx::Postgres> for $t {
            fn decode(
                value: sqlx::postgres::PgValueRef<'r>,
            ) -> Result<Self, Box<dyn std::error::Error + 'static + Send + Sync>> {
                let s: String = <String as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
                let s = format!("\"{}\"", s);
                Ok(serde_json::from_str(&s)?)
            }
        }

        impl std::fmt::Display for $t {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let s = serde_json::to_string(self).map_err(|_| std::fmt::Error)?;
                write!(f, "{}", s.trim_matches('"'))
            }
        }
    };
}

// -----------------------------------------------------------------------------
// Newtype IDs (Type Safety)
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct UserId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct OutletId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct ProductId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct ClaimId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct AssetId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct ComplaintId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct OrganizationId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct PermissionId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct RoleId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct AuditId(pub Uuid);

// -----------------------------------------------------------------------------
// Identity Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEntityType {
    User,
    Organization,
    Product,
    Asset,
    Outlet,
    Complaint,
    Role,
    WorkflowInstance,
    Warranty,
    Attachment,
}
impl_sqlx_enum_as_text!(AuditEntityType);

// Workflow
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct WorkflowDefinitionId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct WorkflowStateId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct WorkflowTransitionId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct WorkflowInstanceId(pub Uuid);

// Warranty
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct WarrantyId(pub Uuid);

// Attachment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct AttachmentId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentEntityType {
    Complaint,
    Warranty,
    Asset,
    Outlet,
}
impl_sqlx_enum_as_text!(AttachmentEntityType);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Distributor,
    Dealer,
    Manager,
    Engineer,
    Sales,
    Customer,
}
impl_sqlx_enum_as_text!(UserRole);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Department {
    Sales,
    Service,
    Operations,
    Finance,
    Executive,
}
impl_sqlx_enum_as_text!(Department);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Designation {
    RegionalManager,
    AreaManager,
    TerritoryManager,
    ServiceEngineer,
    Technician,
    SupportStaff,
}
impl_sqlx_enum_as_text!(Designation);

// -----------------------------------------------------------------------------
// Organization Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    North,
    South,
    East,
    West,
    Central,
}
impl_sqlx_enum_as_text!(Region);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    Region,
    Area,
    Territory,
    Branch,
}
impl_sqlx_enum_as_text!(NodeType);

// -----------------------------------------------------------------------------
// Outlet Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutletType {
    Distributor,
    Dealer,
    ExclusiveStore,
}
impl_sqlx_enum_as_text!(OutletType);

// -----------------------------------------------------------------------------
// Product Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductCategory {
    AutomotiveBattery,
    ERickshawBattery,
    InverterBattery,
    SolarBattery,
    TallTubularBattery,
    Charger,
    LithiumBattery,
    LithiumEss,
}
impl_sqlx_enum_as_text!(ProductCategory);

// -----------------------------------------------------------------------------
// Inventory Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AssetStatus {
    #[default]
    Manufactured,
    InTransit,
    InStock,
    Sold,
    Installed,
    UnderService,
    Scrapped,
}
impl_sqlx_enum_as_text!(AssetStatus);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryMovementType {
    Inward,
    Outward,
    Return,
    Replacement,
    Adjustment,
    Transfer,
}
impl_sqlx_enum_as_text!(InventoryMovementType);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AssetCondition {
    #[default]
    New,
    Used,
    Damaged,
    Repaired,
    Scrapped,
}
impl_sqlx_enum_as_text!(AssetCondition);

// -----------------------------------------------------------------------------
// Warranty Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ClaimStatus {
    #[default]
    Initiated,
    ReceivedAtOutlet,
    ReceivedAtWarehouse,
    Testing,
    Approved,
    Rejected,
    ReplacementIssued,
    Settled,
    Closed,
}
impl_sqlx_enum_as_text!(ClaimStatus);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarrantySettlementType {
    Replacement,
    Repair,
    Reject,
    ProRata,
}
impl_sqlx_enum_as_text!(WarrantySettlementType);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestType {
    RegularWarranty,
    Goodwill,
    DeadOnArrival,
    TransitDamage,
}
impl_sqlx_enum_as_text!(RequestType);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureCause {
    Sulfation,
    ShortCircuit,
    GridCorrosion,
    PhysicalDamage,
    DeepDischarge,
    Other,
}
impl_sqlx_enum_as_text!(FailureCause);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatteryStage {
    Receipt,
    InitialCharging,
    LoadTest,
    HrdTest,
    FinalObservation,
}
impl_sqlx_enum_as_text!(BatteryStage);

// -----------------------------------------------------------------------------
// Workflow Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WorkItemStatus {
    #[default]
    Draft,
    Pending,
    Approved,
    Rejected,
    Completed,
    Cancelled,
}
impl_sqlx_enum_as_text!(WorkItemStatus);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WarrantyStatus {
    #[default]
    Active,
    Expired,
    Claimed,
    Void,
}
impl_sqlx_enum_as_text!(WarrantyStatus);

// -----------------------------------------------------------------------------
// Complaint Enums
// -----------------------------------------------------------------------------

/// Complaint lifecycle status
/// Deterministic state machine - no skipping states
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComplaintStatus {
    /// Initial state - complaint registered
    Open,
    /// Under investigation by ASI/engineer
    Investigating,
    /// Engineer assigned, work in progress
    Assigned,
    /// Issue resolved, awaiting closure
    Resolved,
    /// Complaint rejected (invalid/duplicate)
    Rejected,
    /// Final state - complaint closed
    Closed,
}
impl_sqlx_enum_as_text!(ComplaintStatus);

/// Type of customer request
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComplaintRequestType {
    /// Battery performance issues
    Performance,
    /// Physical damage to battery
    Damage,
    /// Request for replacement
    Replacement,
    /// Other issues
    Other,
}
impl_sqlx_enum_as_text!(ComplaintRequestType);

// -----------------------------------------------------------------------------
// Organization Enums
// -----------------------------------------------------------------------------

/// Organization hierarchy type
/// Defines the structural level in the business hierarchy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrganizationType {
    /// Top-level company entity
    Company,
    /// Geographic region
    Region,
    /// Sales/service outlet
    Outlet,
    /// Service management head
    ServiceHead,
    /// Fallback/default organization
    Fallback,
    /// Warehouse/storage facility
    Warehouse,
    /// Geographic branch/office
    Branch,
}
impl_sqlx_enum_as_text!(OrganizationType);

/// Organization operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OrganizationStatus {
    Active,
    Inactive,
    #[default]
    Onboarding,
}
impl_sqlx_enum_as_text!(OrganizationStatus);
