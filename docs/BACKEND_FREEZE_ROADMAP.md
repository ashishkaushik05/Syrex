# Syrex Backend Freeze Roadmap Checklists

## Phase 21: Core CRUD Completion (Priority 1)

### User Management
- [x] Add `GET /auth/users` - List all users with pagination (limit/offset)
- [x] Add `GET /auth/users?search={query}` - Search by name/phone
- [x] Add `GET /auth/users/{id}` - Get user by ID
- [x] Add `PATCH /auth/users/{id}` - Admin update user (name, email, status)
- [x] Add `DELETE /auth/users/{id}` - Soft delete user

### Asset Management
- [x] Add `GET /assets` - List all assets with pagination
- [x] Add `GET /assets?outlet_id={id}` - Filter by outlet
- [x] Add `GET /assets?product_id={id}` - Filter by product
- [x] Add `GET /assets?status={status}` - Filter by status
- [x] Add `GET /assets?search={serial}` - Search by serial prefix
- [x] Add `PATCH /assets/{id}` - Update asset details

### Product Management
- [x] Add `PATCH /products/{id}` - Update product
- [x] Add `DELETE /products/{id}` - Soft delete product
- [x] Add `GET /products?category={cat}` - Filter by category
- [x] Add `GET /products?search={query}` - Search by name

### IAM Management
- [x] Add `GET /iam/roles` - List all roles
- [x] Add `GET /iam/roles/{id}` - Get role details
- [x] Add `GET /iam/roles/{id}/permissions` - List role permissions
- [x] Add `GET /iam/permissions` - List all permissions
- [x] Add `GET /iam/permissions/{id}` - Get permission details
- [x] Add `POST /iam/permissions` - Create permission (expose existing service)
- [x] Add `POST /iam/roles/{id}/permissions` - Attach permission to role
- [x] Add `DELETE /iam/roles/{id}/permissions/{perm_id}` - Detach permission
- [x] Add `DELETE /orgs/{org_id}/users/{user_id}/roles/{role_id}` - Unassign role

### Workflow Visibility
- [x] Add `GET /workflow/definitions` - List all definitions
- [x] Add `GET /workflow/definitions/{id}` - Get definition details
- [x] Add `GET /workflow/definitions/{id}/states` - List states
- [x] Add `GET /workflow/definitions/{id}/transitions` - List transitions
- [x] Add `GET /workflow/instances` - List instances with filters
- [x] Add `GET /workflow/instances/{id}` - Get instance details
- [x] Add `GET /workflow/instances/{id}/history` - Get transition history

### Organization Enhancements
- [x] Add `POST /orgs/{id}/restore` - Restore soft-deleted org
- [x] Add `GET /orgs/{id}/hierarchy` - Get full org tree
- [x] Add `GET /orgs?search={query}` - Search by name

### Minor Additions
- [x] Add `PATCH /complaints/{id}` - Update complaint details
- [x] Add `GET /warranties?outlet_id={id}` - Filter warranties
- [x] Add `GET /warranties?asset_id={id}` - Filter warranties
- [x] Add pagination to audit endpoints

---

## Phase 22: User Context & Security (Priority 1)

### Fix User Context Extraction
- [x] Fix `auth/middleware.rs:85` - Fetch actual phone from database
- [x] Fix `attachment/api.rs:40,42` - Extract user_id from Identity
- [x] Fix `attachment/api.rs:85,88` - Extract user_id from Identity (not Uuid::nil())
- [x] Update `auth/repo.rs` to JOIN users table in `get_session`
- [x] Update `auth/service.rs` to return `(Session, User)` tuple
- [x] Test user_id propagation in all endpoints

### Extend /me Endpoint
- [x] Update `GET /auth/me` to return aggregated user context:
  - [x] User profile (flattened in response)
  - [x] Organizations with roles and permissions per org
  - [x] Created `AuthMeResponse` and `UserOrgSummary` models
  - [x] Implemented `get_full_profile` service function
  - [x] Single endpoint replaces multiple separate requests

### Permission Enforcement
- [x] Create `PermissionGuard` middleware foundation in `middleware/permission.rs`
- [x] Implement full middleware with Transform and Service traits
- [x] **Type Safety**: Migrated to `PermissionKey` enum (27 variants)
- [x] **Performance**: Wrapped `Identity` in `Arc<T>` for efficient cloning
- [x] **Caching**: Batch query for all permissions (O(1) HashSet lookups)
- [x] Apply permission guards to:
  - [x] Organizations (using `OrgView`, `OrgManage`)
  - [x] IAM (using `IamView`, `IamManage`)
  - [x] Products (require `CatalogRead`, `CatalogWrite`, `CatalogDelete`)
  - [x] Assets (require `AssetsRead`, `AssetsWrite`, `AssetsDelete`)
  - [x] Outlets (require `OutletRead`, `OutletWrite`, `OutletDelete`)
  - [x] Complaints (require `ComplaintRead`, `ComplaintWrite`)
  - [x] Warranty (require `WarrantyRead`, `WarrantyWrite`)
  - [x] Attachments (require `AttachmentRead`, `AttachmentWrite`, `AttachmentDelete`)
  - [x] Audit (require `AuditView`)
  - [x] Reporting (require `ReportsView`)
  - [x] Workflow (require `WorkflowManage`, `WorkflowExecute`)
- [x] Document required permissions in API spec (see `docs/AUTH_SYSTEM.md`, `docs/MIDDLEWARE_GUIDE.md`)
- [x] Seed default permissions in migration

### Session Improvements
- [x] Add session renewal endpoint `POST /auth/refresh`
- [x] Add concurrent session limit (max 5 per user)
- [x] Add runtime session cleanup (runs on startup, needs cron job)
- [x] Add `GET /auth/sessions` - List user's active sessions
- [x] Add `DELETE /auth/sessions/{id}` - Revoke specific session

---

## Phase 23: Validation & Sanitization (Priority 1)

### Apply Validation
- [x] Create validation macro or trait for DTOs
- [x] Apply to all DTOs:
  - [x] Auth: phone (10-15 digits), password (min 8 chars)
  - [x] Organizations: name (1-255 chars)
  - [x] Outlets: phone, email, GST, PAN formats
  - [x] Products: name, prices (positive), percentages (0-100)
  - [x] Assets: serial number format
  - [x] Complaints: customer phone, description (max length)
  - [x] Warranty: dates (purchase < expiry)
  - [x] Attachments: file size (max 10MB), MIME types (whitelist)
- [x] Enforce pagination limits (max 100 per page)
- [x] Add UUID validation to path params

### Apply Sanitization
- [x] Sanitize all text inputs before storage:
  - [x] User names, emails
  - [x] Organization names
  - [x] Outlet names, addresses
  - [x] Product names, descriptions
  - [x] Complaint descriptions
  - [x] Warranty notes
- [x] Trim whitespace
- [x] Collapse multiple spaces
- [x] Remove control characters
- [x] Normalize unicode

### Error Handling
- [x] Return validation errors with field names
- [x] Use consistent error format: `{error: {code, message, fields: [{field, error}]}}`
- [x] Add field-level error messages

---

## Phase 24: Consistency & Standards (Priority 2)

### Standardize Pagination
- [x] Choose standard: `limit/offset` with `total` count
- [x] Update all list endpoints
- [x] Updated modules: Auth, Organization, Outlet, Product, Inventory, Complaint, Warranty
- [x] Workflow module already standardized
- [x] Document pagination in API spec

### Standardize Error Format
- [x] Implement `From<AuthError> for AppError` conversion
- [/] Deprecate old AuthError format (pending full refactor)
- [x] Ensure all errors return consistent JSON structure with `ErrorResponse`
- [x] Validation errors use `StructuredValidation` variant

### Standardize Response Status
- [x] All creates: `201 Created`
- [x] All soft deletes: `200 OK` with deleted entity
- [x] All hard deletes: `204 No Content`
- [x] All updates: `200 OK`
- [x] All reads: `200 OK` or `404 Not Found`

### Add Search Consistency
- [x] All search uses `?search={query}` param
- [x] Search is case-insensitive (ILIKE)
- [x] Search uses ILIKE with % wildcards
- [x] Implemented search for:
  - [x] Outlet (name, city, state, phone)
  - [x] Complaint (customer name, phone, description)
  - [x] Warranty (customer name, phone)
  - [x] Inventory (serial number)
- [x] Document searchable fields per endpoint

### Fix Reporting org_id
- [/] Schema update required: Add `org_id` to `outlets` table (In Progress - Phase 25)
- [/] Update all reporting service functions to filter by org_id (In Progress - Phase 25)

---

## Phase 25: Reporting & Analytics (Priority 2)

### Schema Enhancement for Org Scoping
- [x] Create migration: Add `org_id` to `outlets` table
- [x] Update `Outlet` struct in `outlet/models.rs` with `org_id` field
- [x] Update `CreateOutletRequest` and `UpdateOutletRequest` with `org_id`
- [x] Update `outlet/repo.rs` queries to persist `org_id`
- [x] Apply migration to database
- [x] Update reporting queries to filter by `org_id`

### Reporting Module Enhancements
- [x] Update `GET /reports/inventory/stock` to accept `org_id` param
  - [x] Filter assets by outlets belonging to org
  - [x] Return `PaginatedResponse` format
- [x] Update `GET /reports/complaints/summary` to accept `org_id` param
  - [x] Filter complaints by outlets belonging to org
- [x] Update `GET /reports/complaints` to return `PaginatedResponse`
  - [x] Add `org_id` filtering
- [x] Update `GET /reports/warranty/summary` to accept `org_id` param
  - [x] Filter warranties via asset -> outlet -> org chain
- [x] Update `GET /reports/assets/failure-rate` to accept `org_id` param
  - [x] Filter by org-owned outlets

### Dashboard Stats Endpoint
- [x] Create `GET /api/v1/dashboard/stats?org_id={id}`
- [x] Return aggregated stats

### Batch Operations
- [x] Add `POST /api/v1/assets/batch/transfer` - Bulk transfer
- [x] Add `POST /api/v1/users/batch/assign` - Bulk assign to org
- [x] Add `PATCH /api/v1/outlets/batch/update` - Bulk update
- [x] Add `DELETE /api/v1/assets/batch/delete` - Bulk delete

### Analytics Endpoints
- [x] Add `GET /api/v1/analytics/sales-trend?org_id={id}&period={month}`
- [x] Add `GET /api/v1/analytics/complaint-trend?org_id={id}&period={month}`
- [x] Add `GET /api/v1/analytics/warranty-trend?org_id={id}&period={month}`
- [x] Add `GET /api/v1/analytics/top-products?org_id={id}&limit=10`
- [x] Add `GET /api/v1/analytics/top-outlets?org_id={id}&limit=10`

### Export Endpoints
- [x] Add `GET /api/v1/export/assets?org_id={id}&format=csv`
- [x] Add `GET /api/v1/export/complaints?org_id={id}&format=csv`
- [x] Add `GET /api/v1/export/warranties?org_id={id}&format=csv`
- [x] Add `GET /api/v1/export/audit?org_id={id}&format=csv`

---

## Phase 26: Production Hardening (Priority 1)

### Fix Unwraps
- [x] Fix `middleware/rate_limit.rs:142` - Handle poisoned mutex
- [x] Fix `middleware/request_id.rs:61` - Handle invalid header values
- [x] Fix `common/http_error.rs:91` - Handle header conversion errors
- [x] Add error logging for all failure cases

### Database Optimization
- [x] Add indexes:
  - [x] `users(phone)` - Login queries
  - [x] `sessions(user_id, expires_at)` - Session validation
  - [x] `assets(serial_number)` - Asset lookup
  - [x] `assets(current_outlet_id)` - Outlet filtering
  - [x] `complaints(asset_id, status)` - Complaint filtering
  - [x] `warranties(asset_id, outlet_id)` - Warranty filtering
  - [x] `audit_logs(entity_type, entity_id)` - Audit queries
  - [x] `workflow_instances(entity_type, entity_id)` - Workflow queries
- [x] Add composite indexes for common queries
- [x] Run EXPLAIN ANALYZE on all list endpoints

### Rate Limiting Enhancements
- [x] Add per-endpoint rate limits (stricter for writes)
- [x] Add IP whitelist for internal services
- [x] Add rate limit bypass for admin users
- [x] Log rate limit violations

### Attachment Limits
- [x] Enforce max file size (10MB default, configurable)
- [x] Enforce MIME type whitelist (images, PDFs, documents)
- [x] Add virus scanning hook (placeholder for future)
- [x] Add storage quota per org (stub implementation)

### Error Logging
- [x] Add structured logging for all errors
- [x] Log request context (user_id, org_id, request_id)
- [x] Add error aggregation (count by type STUB)
- [x] Add alerting for critical errors (STUB)

### Health Checks
- [x] Enhance `/health` to check:
  - [x] Database connectivity
  - [x] MinIO connectivity
  - [ ] Session store health
  - [ ] Rate limiter health
- [x] Add `/health/ready` for readiness probe
- [x] Add `/health/live` for liveness probe

---

## Phase 27: Documentation & Testing (Priority 2)

### Code Hygiene
- [x] Fix Clippy lints (redundant closures, collapsible ifs)
- [x] Fix manual range checks
- [x] Address "too many arguments" warnings (allow or refactor)
- [x] Ensure clean `cargo check` and `cargo clippy`

### Update API Documentation
- [ ] Update `FRONTEND_INTEGRATION_SPEC.md` with all new endpoints
- [ ] Document all permission requirements
- [ ] Document all validation rules
- [ ] Document all error codes
- [ ] Add request/response examples for all endpoints
- [ ] Document rate limits per endpoint

### Integration Tests
- [x] Add tests for auth flow (register, login, logout, refresh)
- [x] Add tests for user CRUD
- [x] Add tests for org CRUD and hierarchy
- [x] Add tests for IAM (roles, permissions, assignments)
- [x] Add tests for product/asset CRUD
- [x] Add tests for outlet CRUD
- [x] Add tests for complaint lifecycle
- [ ] Add tests for workflow transitions
- [x] Add tests for warranty lifecycle
- [ ] Add tests for attachment upload/download
- [ ] Add tests for reporting endpoints
- [x] Add tests for permission enforcement
- [ ] Add tests for validation/sanitization

### Load Testing
- [ ] Test list endpoints with 10k+ records
- [ ] Test concurrent requests (100+ users)
- [ ] Test rate limiting under load
- [ ] Test database connection pool
- [ ] Identify and fix bottlenecks

### Migration Testing
- [ ] Test migrations on fresh database
- [ ] Test migrations with existing data
- [ ] Test rollback scenarios
- [ ] Document migration order

---

## Phase 28: Replacement Workflow Implementation (Priority 1)

### Phase 28.1: Foundation & Infrastructure

#### Error Type Definitions
- [x] Add to `src/complaint/errors.rs`:
  - [x] `WarrantyAlreadyExists` variant
  - [x] `WarrantyExpired` variant
  - [x] `InvalidState(String)` variant
  - [x] `InvalidRequestType(String)` variant
  - [x] `AssetNotEligible(String)` variant
- [x] Add to `src/warranty/errors.rs`:
  - [x] `NotFound` variant
  - [x] `InvalidState(String)` variant
  - [x] `WorkflowNotFound` variant
  - [x] `StateNotFound` variant
  - [x] `ReplacementAssetNotFound` variant
  - [x] `ReplacementAssetNotAvailable(String)` variant
  - [x] `ProductMismatch(String)` variant
  - [x] `AssetLocationMismatch(String)` variant
  - [x] `WarrantyExpired` variant

#### Data Models
- [x] Create `CreateWarrantyFromComplaintRequest` in `src/complaint/models.rs`
  - [x] Fields: `purchase_date`, `warranty_expiry`, `notes`
  - [x] Validation: `validate_date_not_past`, `validate_warranty_not_expired`
- [x] Create `UpdateTestReportRequest` in `src/warranty/models.rs`
  - [x] Field: `test_report: serde_json::Value`
  - [x] Optional: Define `TestReport` struct for structured validation
- [x] Create `ExecuteReplacementRequest` in `src/warranty/models.rs`
  - [x] Fields: `replacement_asset_id`, `replacement_reason`, `notes`
  - [x] Validation: Length constraints
- [x] Create `ExecuteReplacementResponse` in `src/warranty/models.rs`
  - [x] Fields: `warranty_id`, `old_asset_id`, `new_asset_id`, `workflow_state`, `inventory_movement_id`, `message`

#### Repository Methods
- [x] Add `warranty::repo::get_warranty_by_complaint_id`
  - [x] SQL: `SELECT * FROM warranties WHERE complaint_id = $1 LIMIT 1`
  - [x] Return: `Option<Warranty>`
- [x] Add `warranty::repo::update_test_report`
  - [x] SQL: `UPDATE warranties SET test_report = $1, updated_at = NOW() WHERE id = $2 RETURNING *`
  - [x] Return: `Warranty`
- [x] Add `warranty::repo::execute_replacement_tx`
  - [x] Accept: `&mut Transaction` (not `&PgPool`)
  - [x] Execute 4 SQL queries atomically:
    1. Update old asset to `scrapped`
    2. Update new asset to `sold`
    3. Create inventory movement
    4. Update warranty notes
  - [x] Return: `movement_id`

#### Transaction Support for Workflow Service
- [x] Add `workflow::service::transition_tx` function
  - [x] Accept: `&mut Transaction` instead of `&PgPool`
  - [x] Enable atomic workflow transitions within larger transactions
  - [x] **CRITICAL**: This unblocks Route 3 implementation

### Phase 28.2: Core Route Implementation

#### Route 1: Create Warranty from Complaint
- [x] Implement `complaint::service::create_warranty_from_complaint`
  - [x] Validation (6 checks):
    1. Complaint exists
    2. Complaint status is `Resolved`
    3. Request type is `Replacement`
    4. No existing warranty for complaint
    5. Warranty not expired
    6. Asset not scrapped
  - [x] Create warranty via `warranty::service::create_warranty`
  - [x] Link `complaint_id` in warranty
  - [x] Optionally close complaint
- [x] Implement `complaint::api::create_warranty_from_complaint` handler
  - [x] Extract user context from `HttpRequest`
  - [x] Call service method
  - [x] Return `201 Created` with warranty
- [x] Register route in `complaint::api::configure`
  - [x] Path: `/{id}/create-warranty`
  - [x] Method: POST
  - [x] Guard: `PermissionKey::ComplaintWrite`

#### Route 2: Update Test Report
- [x] Implement `warranty::service::update_test_report`
  - [x] Validation (3 checks):
    1. Warranty exists
    2. Workflow state is `inspection`
    3. JSON is valid
  - [x] Update `test_report` field
  - [x] Return updated warranty
- [x] Implement `warranty::api::update_test_report` handler
  - [x] Extract warranty ID from path
  - [x] Call service method
  - [x] Return `200 OK` with warranty
- [x] Register route in `warranty::api::configure`
  - [x] Path: `/{id}/test-report`
  - [x] Method: PATCH
  - [x] Guard: `PermissionKey::WarrantyWrite`

#### Route 3: Execute Replacement
- [x] Implement `warranty::service::execute_replacement`
  - [x] Validation (5 checks):
    1. Warranty in `approved` state
    2. Replacement asset exists
    3. Replacement asset is `in_stock`
    4. Product IDs match
    5. Outlet IDs match
  - [x] Begin transaction
  - [x] Call `warranty::repo::execute_replacement_tx`
  - [x] Call `workflow::service::transition_tx` (within same transaction)
  - [x] Commit transaction
  - [x] Return `ExecuteReplacementResponse`
- [x] Implement `warranty::api::execute_replacement` handler
  - [x] Extract user context
  - [x] Call service method
  - [x] Return `200 OK` with response
- [x] Register route in `warranty::api::configure`
  - [x] Path: `/{id}/execute-replacement`
  - [x] Method: POST
  - [x] Guard: `PermissionKey::WarrantyWrite`

#### Concurrent Access Protection
- [x] Add row locking in `execute_replacement_tx`
  - [x] Lock warranty: `SELECT ... FOR UPDATE`
  - [x] Lock replacement asset: `SELECT ... FOR UPDATE`
  - [x] Prevents race conditions

### Phase 28.3: Testing & Validation

#### Unit Tests (19 tests)
- [x] `complaint::service::create_warranty_from_complaint`:
  - [x] Happy path test
  - [x] Complaint not found (404)
  - [x] Complaint not resolved (400)
  - [x] Wrong request type (400)
  - [x] Warranty already exists (400)
  - [x] Warranty expired (400)
  - [x] Asset scrapped (400)
- [x] `warranty::service::update_test_report`:
  - [x] Happy path test
  - [x] Warranty not found (404)
  - [x] Wrong workflow state (400)
  - [x] Invalid JSON (400)
- [x] `warranty::service::execute_replacement`:
  - [x] Happy path test
  - [x] Warranty not found (404)
  - [x] Wrong workflow state (400)
  - [x] Asset not found (404)
  - [x] Asset not in stock (400)
  - [x] Product mismatch (400)
  - [x] Outlet mismatch (400)
  - [x] Transaction rollback test

#### Integration Tests (4 tests)
- [x] Create `tests/integration/replacement_workflow.rs`
  - [x] E2E replacement workflow test (10 steps)
  - [x] Concurrent replacement attempts test
  - [x] Replacement with invalid asset test
  - [x] Transaction consistency test

#### API Tests (5 tests)
- [x] Update `backend/scripts/test-api.js`:
  - [x] Test `POST /complaints/{id}/create-warranty`
  - [x] Test `PATCH /warranties/{id}/test-report`
  - [x] Test `POST /warranties/{id}/execute-replacement`
  - [x] Test permission enforcement
  - [x] Test complete E2E workflow via API

### Phase 28.4: Polish & Documentation

#### Incomplete Implementations
- [x] Add warranty audit trail
  - [x] Update `warranty::service::transition` to call `audit::record`
  - [x] Log: actor, old state, new state
  - [x] Entity type: `AuditEntityType::Warranty`
- [x] Add warranty expiry validation
  - [x] Update `warranty::service::create_warranty`
  - [x] Check: `warranty_expiry > current_date`
  - [x] Return: `WarrantyError::WarrantyExpired` if expired
- [x] Optional: Auto-close complaint after warranty creation
  - [x] Update `complaint::service::create_warranty_from_complaint`
  - [x] Call `complaint::repo::update_status(Closed)` after warranty created

#### API Documentation
- [x] Update `docs/FRONTEND_INTEGRATION_SPEC.md`:
  - [x] Document `POST /complaints/{id}/create-warranty`
  - [x] Document `PATCH /warranties/{id}/test-report`
  - [x] Document `POST /warranties/{id}/execute-replacement`
  - [x] Add request/response examples
  - [x] Document validation rules
  - [x] Document error codes
- [x] Create `docs/REPLACEMENT_WORKFLOW.md`:
  - [x] Document complete replacement lifecycle
  - [x] Include state diagrams
  - [x] Document business rules
  - [x] Add troubleshooting guide

#### Code Review & Cleanup
- [x] Run `cargo clippy` and fix warnings
- [x] Run `cargo fmt` for consistent formatting
- [x] Remove debug logging
- [x] Add inline documentation for complex logic
- [x] Review error messages for clarity

---

## Phase 29: System Invariants & Enforcement (Priority 1)

### Phase 29.1: Database-Level Constraints
- [x] Create migration for constraints (CHK_warranty_dates, CHK_asset_status)
- [x] Apply migration
- [x] Verify constraints reject invalid data

### Phase 29.2: Workflow Invariants
- [x] Implement checking logic in `backend/src/workflow/invariants.rs`
- [x] Integrate with `backend/src/workflow/engine.rs`
- [x] Verify with integration tests (e.g., ensure `approve` requires `test_report`)

### Phase 29.3: Operational Hardening
- [x] Code Optimization (Reduce clones in hot paths)
- [x] Query Review (Check for N+1 patterns)
- [x] Enhance logging and error handling
- [x] Final `cargo clippy` sweep

---

**End of Roadmap**
