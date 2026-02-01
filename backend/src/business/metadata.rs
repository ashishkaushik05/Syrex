use serde::{Deserialize, Serialize};
use std::fmt;

// -----------------------------------------------------------------------------
// Identity Enums
// -----------------------------------------------------------------------------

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Department {
    Sales,
    Service,
    Operations,
    Finance,
    Executive,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    Region,
    Area,
    Territory,
    Branch,
}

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

// -----------------------------------------------------------------------------
// Product Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductCategory {
    InverterBattery,
    AutoBattery,
    SolarBattery,
    Ups,
    HomeInverter,
}

// -----------------------------------------------------------------------------
// Inventory Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetStatus {
    Manufactured,
    InTransit,
    InStock,
    Sold,
    Installed,
    UnderService,
    Scrapped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InventoryMovementType {
    Inward,
    Outward,
    Return,
    Replacement,
    Adjustment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetCondition {
    New,
    Used,
    Damaged,
    Repaired,
}

// -----------------------------------------------------------------------------
// Warranty Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimStatus {
    Initiated,
    Received,
    Testing,
    Approved,
    Rejected,
    Settled,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarrantySettlementType {
    Replacement,
    Repair,
    Reject,
    ProRata,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestType {
    RegularWarranty,
    Goodwill,
    DeadOnArrival,
    TransitDamage,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatteryStage {
    Receipt,
    InitialCharging,
    LoadTest,
    HrdTest,
    FinalObservation,
}

// -----------------------------------------------------------------------------
// Workflow Enums
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkItemStatus {
    Draft,
    Pending,
    Approved,
    Rejected,
    Completed,
    Cancelled,
}

// -----------------------------------------------------------------------------
// Display Implementations (Optional but helpful)
// -----------------------------------------------------------------------------

impl fmt::Display for UserRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl fmt::Display for ClaimStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
