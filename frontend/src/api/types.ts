// This file is auto-generated/derived from backend Rust structs.
// Do not modify manually unless backend changes.

// Common Types
export type UUID = string
export type DateTime = string // ISO 8601 string
export type Decimal = string // handled as string to preserve precision

// -----------------------------------------------------------------------------
// Metadata & Enums (business/metadata.rs)
// -----------------------------------------------------------------------------

export type PermissionKey =
  | 'org:manage'
  | 'org:view'
  | 'iam:manage'
  | 'iam:view'
  | 'assets:read'
  | 'assets:write'
  | 'assets:delete'
  | 'catalog:read'
  | 'catalog:write'
  | 'catalog:delete'
  | 'outlet:read'
  | 'outlet:write'
  | 'outlet:delete'
  | 'complaint:read'
  | 'complaint:write'
  | 'complaint:delete'
  | 'warranty:read'
  | 'warranty:write'
  | 'attachment:read'
  | 'attachment:write'
  | 'attachment:delete'
  | 'audit:view'
  | 'users:read'
  | 'users:write'
  | 'users:delete'
  | 'reports:view'
  | 'reports:export'
  | 'workflow:view'
  | 'workflow:manage'
  | 'workflow:execute'

export enum AuditEntityType {
  User = 'user',
  Organization = 'organization',
  Product = 'product',
  Asset = 'asset',
  Outlet = 'outlet',
  Complaint = 'complaint',
  Role = 'role',
  WorkflowInstance = 'workflow_instance',
  Warranty = 'warranty',
  Attachment = 'attachment',
}

export enum AttachmentEntityType {
  Complaint = 'complaint',
  Warranty = 'warranty',
  Asset = 'asset',
  Outlet = 'outlet',
}

export enum UserRole {
  Admin = 'admin',
  Distributor = 'distributor',
  Dealer = 'dealer',
  Manager = 'manager',
  Engineer = 'engineer',
  Sales = 'sales',
  Customer = 'customer',
}

export enum Department {
  Sales = 'sales',
  Service = 'service',
  Operations = 'operations',
  Finance = 'finance',
  Executive = 'executive',
}

export enum Designation {
  RegionalManager = 'regional_manager',
  AreaManager = 'area_manager',
  TerritoryManager = 'territory_manager',
  ServiceEngineer = 'service_engineer',
  Technician = 'technician',
  SupportStaff = 'support_staff',
}

export enum Region {
  North = 'north',
  South = 'south',
  East = 'east',
  West = 'west',
  Central = 'central',
}

export enum NodeType {
  Region = 'region',
  Area = 'area',
  Territory = 'territory',
  Branch = 'branch',
}

export enum OrganizationStatus {
  Active = 'active',
  Inactive = 'inactive',
  Onboarding = 'onboarding',
}

export enum OutletType {
  Distributor = 'distributor',
  Dealer = 'dealer',
  ExclusiveStore = 'exclusive_store',
}

export enum ProductCategory {
  AutomotiveBattery = 'automotive_battery',
  ERickshawBattery = 'e_rickshaw_battery',
  InverterBattery = 'inverter_battery',
  SolarBattery = 'solar_battery',
  TallTubularBattery = 'tall_tubular_battery',
  Charger = 'charger',
  LithiumBattery = 'lithium_battery',
  LithiumEss = 'lithium_ess',
}

export enum AssetStatus {
  Manufactured = 'manufactured',
  InTransit = 'in_transit',
  InStock = 'in_stock',
  Sold = 'sold',
  Installed = 'installed',
  UnderService = 'under_service',
  Scrapped = 'scrapped',
}

export enum InventoryMovementType {
  Inward = 'inward',
  Outward = 'outward',
  Return = 'return',
  Replacement = 'replacement',
  Adjustment = 'adjustment',
  Transfer = 'transfer',
}

export enum AssetCondition {
  New = 'new',
  Used = 'used',
  Damaged = 'damaged',
  Repaired = 'repaired',
  Scrapped = 'scrapped',
}

export enum ClaimStatus {
  Initiated = 'initiated',
  ReceivedAtOutlet = 'received_at_outlet',
  ReceivedAtWarehouse = 'received_at_warehouse',
  Testing = 'testing',
  Approved = 'approved',
  Rejected = 'rejected',
  ReplacementIssued = 'replacement_issued',
  Settled = 'settled',
  Closed = 'closed',
}

export enum WarrantySettlementType {
  Replacement = 'replacement',
  Repair = 'repair',
  Reject = 'reject',
  ProRata = 'pro_rata',
}

export enum RequestType {
  RegularWarranty = 'regular_warranty',
  Goodwill = 'goodwill',
  DeadOnArrival = 'dead_on_arrival',
  TransitDamage = 'transit_damage',
}

export enum FailureCause {
  Sulfation = 'sulfation',
  ShortCircuit = 'short_circuit',
  GridCorrosion = 'grid_corrosion',
  PhysicalDamage = 'physical_damage',
  DeepDischarge = 'deep_discharge',
  Other = 'other',
}

export enum BatteryStage {
  Receipt = 'receipt',
  InitialCharging = 'initial_charging',
  LoadTest = 'load_test',
  HrdTest = 'hrd_test',
  FinalObservation = 'final_observation',
}

export enum WorkItemStatus {
  Draft = 'draft',
  Pending = 'pending',
  Approved = 'approved',
  Rejected = 'rejected',
  Completed = 'completed',
  Cancelled = 'cancelled',
}

export enum WarrantyStatus {
  Active = 'active',
  Expired = 'expired',
  Claimed = 'claimed',
  Void = 'void',
}

export enum ComplaintStatus {
  Open = 'open',
  Investigating = 'investigating',
  Assigned = 'assigned',
  Resolved = 'resolved',
  Rejected = 'rejected',
  Closed = 'closed',
}

export enum ComplaintRequestType {
  Performance = 'performance',
  Damage = 'damage',
  Replacement = 'replacement',
  Other = 'other',
}

export enum OrganizationType {
  Company = 'company',
  Region = 'region',
  Outlet = 'outlet',
  ServiceHead = 'service_head',
  Fallback = 'fallback',
  Warehouse = 'warehouse',
}

// -----------------------------------------------------------------------------
// Auth & Identity (auth/models.rs)
// -----------------------------------------------------------------------------

export interface User {
  id: UUID
  phone: string
  name: string | null
  email: string | null
  avatar_url: string | null
  status: string
  created_at: DateTime
}

export interface UserProfile extends User {}

export interface Session {
  id: UUID
  user_id: UUID
  expires_at: DateTime
  created_at: DateTime
}

export interface Identity {
  user_id: UUID
  phone: string
  orgs: UUID[]
  permissions: PermissionKey[] // deserialized from HashSet
}

export interface UpdateProfileRequest {
  name?: string | null
  email?: string | null
  avatar_url?: string | null
}

// -----------------------------------------------------------------------------
// Organization (org/models.rs)
// -----------------------------------------------------------------------------

export interface Organization {
  id: UUID
  name: string
  type: OrganizationType
  parent_id: UUID | null
  manager_id: UUID | null
  status: OrganizationStatus
  created_at: DateTime
  updated_at: DateTime
  deleted_at: DateTime | null
}

export interface CreateOrgRequest {
  name: string
  type: OrganizationType
  parent_id?: UUID | null
  manager_id?: UUID | null
  status?: OrganizationStatus
}

export interface UpdateOrgRequest {
  name?: string | null
  parent_id?: UUID | null
  manager_id?: UUID | null
  status?: OrganizationStatus
}

export interface UserOrgAssignment {
  user_id: UUID
  org_id: UUID
}

export interface ListOrgsFilters {
  org_type?: OrganizationType | null
  parent_id?: UUID | null
  search?: string | null
  status?: OrganizationStatus | null
  include_deleted?: boolean | null
}

export interface OrgHierarchyNode extends Organization {
  manager?: UserProfile | null
}

// -----------------------------------------------------------------------------
// Outlets (outlet/models.rs)
// -----------------------------------------------------------------------------

export interface Outlet {
  id: UUID
  name: string
  outlet_type: OutletType
  phone: string
  email: string | null
  address: string | null
  city: string | null
  state: string | null
  pincode: string | null
  pan_number: string | null
  gst_number: string | null
  aadhar_number: string | null
  brand_name: string | null
  sales_person_name: string | null
  sales_person_number: string | null
  account_holder_name: string | null
  bank_name: string | null
  bank_branch_name: string | null
  bank_account_number: string | null
  ifsc_code: string | null
  account_type: string | null
  parent_id: UUID | null
  org_id: UUID | null
  created_at: DateTime
  updated_at: DateTime
  deleted_at: DateTime | null
}

export interface ListOutletsQuery {
  limit?: number | null
  offset?: number | null
  include_deleted?: boolean | null
  search?: string | null
}

export interface CreateOutletRequest {
  name: string
  outlet_type: OutletType
  phone: string
  email?: string | null
  address?: string | null
  city?: string | null
  state?: string | null
  pincode?: string | null
  pan_number?: string | null
  gst_number?: string | null
  aadhar_number?: string | null
  brand_name?: string | null
  sales_person_name?: string | null
  sales_person_number?: string | null
  account_holder_name?: string | null
  bank_name?: string | null
  bank_branch_name?: string | null
  bank_account_number?: string | null
  ifsc_code?: string | null
  account_type?: string | null
  parent_id?: UUID | null
  org_id?: UUID | null // Often inferred from context, but can be explicit
}

export interface UpdateOutletRequest {
  name?: string | null
  outlet_type?: OutletType | null
  phone?: string | null
  email?: string | null
  address?: string | null
  city?: string | null
  state?: string | null
  pincode?: string | null
  pan_number?: string | null
  gst_number?: string | null
  // ... (add other optional fields as needed based on struct, these are the main ones)
  brand_name?: string | null
  sales_person_name?: string | null
  sales_person_number?: string | null
  account_holder_name?: string | null
  bank_name?: string | null
  bank_branch_name?: string | null
  bank_account_number?: string | null
  ifsc_code?: string | null
  account_type?: string | null
}

// -----------------------------------------------------------------------------
// Catalog (catalog/models.rs)
// -----------------------------------------------------------------------------

export interface Product {
  id: UUID
  name: string
  category: ProductCategory
  description: string | null
  base_price: Decimal
  tax_percentage: Decimal
  threshold: number
  warning_percentage: number
  danger_percentage: number
  brand_name: string
  dimensions: string | null
  filled_weight: Decimal | null
  warranty_months: number
  grace_months: number
  created_at: DateTime
  updated_at: DateTime
}

export interface CreateProductRequest {
  name: string
  category: ProductCategory
  description?: string | null
  base_price: Decimal
  tax_percentage: Decimal
  threshold: number
  warning_percentage: number
  danger_percentage: number
  brand_name: string
  dimensions?: string | null
  filled_weight?: Decimal | null
  warranty_months: number
  grace_months: number
}

export interface UpdateProductRequest {
  name?: string | null
  category?: ProductCategory | null
  description?: string | null
  base_price?: Decimal | null
  tax_percentage?: Decimal | null
  threshold?: number | null
  warning_percentage?: number | null
  danger_percentage?: number | null
  brand_name?: string | null
  dimensions?: string | null
  filled_weight?: Decimal | null
  warranty_months?: number | null
  grace_months?: number | null
}

export interface ListProductsQuery {
  category?: ProductCategory | null
  search?: string | null
  limit?: number | null
  offset?: number | null
}

// -----------------------------------------------------------------------------
// Inventory (inventory/models.rs)
// -----------------------------------------------------------------------------

export interface Asset {
  id: UUID
  product_id: UUID
  serial_number: string
  status: AssetStatus
  condition: AssetCondition
  current_outlet_id: UUID | null
  manufactured_at: DateTime
  created_at: DateTime
  updated_at: DateTime
  attachments: any | null // serde_json::Value
}

export interface LedgerEntry {
  id: UUID
  asset_id: UUID
  movement_type: InventoryMovementType
  from_outlet_id: UUID | null
  to_outlet_id: UUID | null
  notes: string | null
  created_at: DateTime
}

export interface CreateAssetRequest {
  product_id: UUID
  serial_number: string
  current_outlet_id?: UUID | null
  manufactured_at?: DateTime | null
}

export interface UpdateAssetRequest {
  serial_number?: string | null
  status?: string | null // This might be AssetStatus? Backend struct says string in one place, verify?
  // models.rs: pub status: Option<String> in UpdateAssetRequest
  // but AssetStatus enum in Asset struct.
  // Let's keep it string to match request struct or strictly typed if we know better.
  // Keeping string as per rust struct.
  condition?: string | null
  current_outlet_id?: UUID | null
}

export interface TransferAssetRequest {
  to_outlet_id: UUID
  notes?: string | null
}

// -----------------------------------------------------------------------------
// IAM (iam/models.rs)
// -----------------------------------------------------------------------------

export interface Permission {
  id: UUID
  key: string
  description: string | null
  created_at: DateTime
}

export interface Role {
  id: UUID
  name: string
  created_at: DateTime
}

// -----------------------------------------------------------------------------
// Audit (audit/models.rs)
// -----------------------------------------------------------------------------

export interface AuditLog {
  id: UUID
  user_id: UUID | null
  org_id: UUID | null
  type: AuditEntityType
  entity_id: UUID
  action: string
  old_data: any | null
  new_data: any | null
  created_at: DateTime
}

// -----------------------------------------------------------------------------
// Common / Pagination (common/models.rs)
// -----------------------------------------------------------------------------

export interface PaginationParams {
  limit?: number | null
  offset?: number | null
}

export interface PaginationMeta {
  limit: number
  offset: number
  total: number
}

export interface PaginatedResponse<T> {
  data: T[]
  pagination: PaginationMeta
}

// -----------------------------------------------------------------------------
// Auth Requests (auth/models.rs)
// -----------------------------------------------------------------------------

export interface LoginRequest {
  phone?: string | null
  email?: string | null
  password: string
}

export interface CreateUserRequest {
  phone: string
  password: string
}

export interface UpdateUserRequest {
  name?: string | null
  email?: string | null
  avatar_url?: string | null
  status?: string | null
}

export interface UserOrgSummary {
  id: UUID
  name: string
  roles: string[]
  permissions: string[]
}

export interface AuthMeResponse {
  user: UserProfile
  organizations: UserOrgSummary[]
}

// -----------------------------------------------------------------------------
// Inventory Batch Requests (inventory/models.rs)
// -----------------------------------------------------------------------------

export interface BatchCreateAssetItem {
  product_id: UUID
  serial_number: string
  status?: string | null
  condition?: string | null
  purchase_price?: number | null
  purchase_date?: string | null
}

export interface BatchCreateAssetsRequest {
  outlet_id?: UUID | null
  assets: BatchCreateAssetItem[]
}

export interface BatchTransferRequest {
  asset_ids: UUID[]
  to_outlet_id: UUID
  notes?: string | null
}

export interface BatchDeleteRequest {
  asset_ids: UUID[]
}

export interface SellAssetRequest {
  customer_phone: string
  customer_name?: string | null
  sale_date?: string | null // NaiveDate
  sale_price?: Decimal | null
}

// -----------------------------------------------------------------------------
// Outlet Batch Requests (outlet/models.rs)
// -----------------------------------------------------------------------------

export interface BatchUpdateOutletRequest {
  outlet_ids: UUID[]
  updates: UpdateOutletRequest
}

// -----------------------------------------------------------------------------
// IAM Requests (iam/models.rs)
// -----------------------------------------------------------------------------

export interface CreateRoleRequest {
  name: string
}

export interface CreatePermissionRequest {
  key: PermissionKey
  description?: string | null
}

export interface ListAssetsQuery {
  outlet_id?: UUID | null
  product_id?: UUID | null
  status?: string | null
  search?: string | null
  limit?: number | null
  offset?: number | null
}

// -----------------------------------------------------------------------------
// Complaints (complaint/models.rs)
// -----------------------------------------------------------------------------

export interface Complaint {
  id: UUID
  asset_id: UUID
  outlet_id: UUID | null
  customer_name: string
  customer_phone: string
  alternate_phone: string | null
  address: string | null
  city: string | null
  state: string | null
  pincode: string | null
  description: string
  request_type: ComplaintRequestType
  assigned_asi: UUID | null
  assigned_engineer: UUID | null
  status: ComplaintStatus
  created_at: DateTime
  updated_at: DateTime
}

export interface CreateComplaintRequest {
  asset_id: UUID
  outlet_id?: UUID | null
  customer_name: string
  customer_phone: string
  alternate_phone?: string | null
  address?: string | null
  city?: string | null
  state?: string | null
  pincode?: string | null
  description: string
  request_type: ComplaintRequestType
}

export interface AssignEngineerRequest {
  assigned_asi?: UUID | null
  assigned_engineer: UUID
}

export interface UpdateComplaintRequest {
  customer_name?: string | null
  customer_phone?: string | null
  alternate_phone?: string | null
  address?: string | null
  city?: string | null
  state?: string | null
  pincode?: string | null
  description?: string | null
  request_type?: ComplaintRequestType | null
}

export interface ListComplaintsQuery {
  asset_id?: UUID | null
  outlet_id?: UUID | null
  status?: ComplaintStatus | null
  limit?: number | null
  offset?: number | null
  search?: string | null
}

export interface CreateWarrantyFromComplaintRequest {
  purchase_date: string // NaiveDate
  warranty_expiry: string // NaiveDate
  notes?: string | null
}
