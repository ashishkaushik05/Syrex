# Missing Routes Report - Replacement Workflow

## Overview

This document specifies the **3 critical missing routes** required to complete the replacement workflow in Syrex. Each route is documented with exact specifications for implementation.

---

## 1. Create Warranty from Complaint

### Route Specification

**Endpoint**: `POST /api/v1/complaints/{id}/create-warranty`

**HTTP Method**: POST

**Permission Required**: `complaint:write` OR `warranty:write`

**Path Parameters**:
- [id](file:///home/ashish/Documents/code/Syrex/backend/src/auth/middleware.rs#18-19) (UUID) - Complaint ID

**Request Body**:
```json
{
  "purchase_date": "2023-01-15",  // ISO 8601 date
  "warranty_expiry": "2026-01-15" // ISO 8601 date (optional, can be calculated)
}
```

**Success Response**: `201 Created`
```json
{
  "id": "warranty-uuid",
  "asset_id": "asset-uuid",
  "complaint_id": "complaint-uuid",
  "outlet_id": "outlet-uuid",
  "workflow_instance_id": "workflow-instance-uuid",
  "customer_name": "John Doe",
  "customer_phone": "9876543210",
  "purchase_date": "2023-01-15",
  "warranty_expiry": "2026-01-15",
  "test_report": null,
  "notes": null,
  "created_at": "2026-02-11T13:45:00Z",
  "updated_at": "2026-02-11T13:45:00Z"
}
```

**Error Responses**:
- `404 Not Found` - Complaint not found
- `400 Bad Request` - Complaint not in valid state (must be `resolved`)
- `400 Bad Request` - Warranty already exists for this complaint
- `400 Bad Request` - Warranty expired (warranty_expiry < current_date)
- `400 Bad Request` - Asset not eligible for warranty

### Validation Logic

```rust
// 1. Verify complaint exists
let complaint = repo::get_complaint(pool, complaint_id)
    .await?
    .ok_or(ComplaintError::NotFound)?;

// 2. Verify complaint is resolved
if complaint.status != ComplaintStatus::Resolved {
    return Err(ComplaintError::InvalidState(
        "Complaint must be resolved before creating warranty"
    ));
}

// 3. Verify complaint request_type is replacement
if complaint.request_type != ComplaintRequestType::Replacement {
    return Err(ComplaintError::InvalidRequestType(
        "Only replacement complaints can create warranties"
    ));
}

// 4. Verify no existing warranty for this complaint
let existing = repo::get_warranty_by_complaint_id(pool, complaint_id).await?;
if existing.is_some() {
    return Err(ComplaintError::WarrantyAlreadyExists);
}

// 5. Verify warranty not expired
if warranty_expiry < chrono::Utc::now().date_naive() {
    return Err(ComplaintError::WarrantyExpired);
}

// 6. Get asset and verify eligibility
let asset = inventory_repo::get_asset_by_id(pool, complaint.asset_id)
    .await?
    .ok_or(ComplaintError::AssetNotFound)?;

if asset.status == AssetStatus::Scrapped {
    return Err(ComplaintError::AssetNotEligible("Asset is scrapped"));
}
```

### Expected DB Mutations

1. **warranties** table:
   - Insert new row
   - Set `complaint_id = complaint.id`
   - Copy `customer_name`, `customer_phone` from complaint
   - Set `asset_id`, `outlet_id` from complaint

2. **workflow_instances** table:
   - Insert new instance
   - Set `workflow_definition_id` = warranty_claim definition
   - Set `current_state_id` = 'created' state
   - Set `entity_type = 'warranty'`
   - Set `entity_id = warranty.id`

3. **complaints** table (optional):
   - Update `status = 'closed'`

### Implementation Location

**File**: [src/complaint/api.rs](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs)

**Handler Function**:
```rust
pub async fn create_warranty_from_complaint(
    pool: web::Data<PgPool>,
    id: web::Path<ComplaintId>,
    req: ValidatedJson<CreateWarrantyFromComplaintRequest>,
) -> Result<impl Responder, AuthError>
```

**Service Function** ([src/complaint/service.rs](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/service.rs)):
```rust
pub async fn create_warranty_from_complaint(
    pool: &PgPool,
    complaint_id: ComplaintId,
    req: CreateWarrantyFromComplaintRequest,
) -> Result<Warranty, ComplaintError>
```

**Route Registration** (`src/complaint/api.rs::configure`):
```rust
.service(
    web::resource("/{id}/create-warranty")
        .route(web::post().to(create_warranty_from_complaint))
        .wrap(PermissionGuard::new(PermissionKey::ComplaintWrite)),
)
```

---

## 2. Update Warranty Test Report

### Route Specification

**Endpoint**: `PATCH /api/v1/warranties/{id}/test-report`

**HTTP Method**: PATCH

**Permission Required**: `warranty:write`

**Path Parameters**:
- [id](file:///home/ashish/Documents/code/Syrex/backend/src/auth/middleware.rs#18-19) (UUID) - Warranty ID

**Request Body**:
```json
{
  "test_report": {
    "voltage": "11.8V",
    "load_test": "failed",
    "hrd_test": "failed",
    "sulfation": true,
    "physical_damage": false,
    "recommendation": "replacement",
    "tested_by": "engineer-uuid",
    "test_date": "2026-02-11T10:30:00Z"
  }
}
```

**Success Response**: `200 OK`
```json
{
  "id": "warranty-uuid",
  "test_report": {
    "voltage": "11.8V",
    "load_test": "failed",
    ...
  },
  ...
}
```

**Error Responses**:
- `404 Not Found` - Warranty not found
- `400 Bad Request` - Warranty not in `inspection` state
- `400 Bad Request` - Invalid JSON structure

### Validation Logic

```rust
// 1. Verify warranty exists
let warranty = repo::get_warranty(pool, warranty_id)
    .await?
    .ok_or(WarrantyError::NotFound)?;

// 2. Get current workflow state
let instance = workflow_service::get_instance(pool, warranty.workflow_instance_id)
    .await?
    .ok_or(WarrantyError::WorkflowNotFound)?;

let state = workflow_service::get_state(pool, instance.current_state_id)
    .await?
    .ok_or(WarrantyError::StateNotFound)?;

// 3. Verify warranty is in inspection state
if state.key != "inspection" {
    return Err(WarrantyError::InvalidState(
        "Test report can only be updated during inspection"
    ));
}

// 4. Validate JSON structure (optional schema validation)
// Can use serde_json::Value or define a TestReport struct
```

### Expected DB Mutations

1. **warranties** table:
   - Update `test_report` JSONB field
   - Update `updated_at` timestamp

### Implementation Location

**File**: [src/warranty/api.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/api.rs)

**Handler Function**:
```rust
pub async fn update_test_report(
    pool: web::Data<PgPool>,
    id: web::Path<WarrantyId>,
    req: ValidatedJson<UpdateTestReportRequest>,
) -> Result<HttpResponse, WarrantyError>
```

**Service Function** ([src/warranty/service.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/service.rs)):
```rust
pub async fn update_test_report(
    pool: &PgPool,
    warranty_id: WarrantyId,
    test_report: serde_json::Value,
) -> Result<Warranty, WarrantyError>
```

**Route Registration** (`src/warranty/api.rs::configure`):
```rust
.service(
    web::resource("/{id}/test-report")
        .route(web::patch().to(update_test_report))
        .wrap(PermissionGuard::new(PermissionKey::WarrantyWrite)),
)
```

---

## 3. Execute Replacement

### Route Specification

**Endpoint**: `POST /api/v1/warranties/{id}/execute-replacement`

**HTTP Method**: POST

**Permission Required**: `warranty:write` AND `assets:write`

**Path Parameters**:
- [id](file:///home/ashish/Documents/code/Syrex/backend/src/auth/middleware.rs#18-19) (UUID) - Warranty ID

**Request Body**:
```json
{
  "replacement_asset_id": "new-asset-uuid",
  "replacement_reason": "sulfation",
  "notes": "Replaced under warranty"
}
```

**Success Response**: `200 OK`
```json
{
  "warranty_id": "warranty-uuid",
  "old_asset_id": "old-asset-uuid",
  "new_asset_id": "new-asset-uuid",
  "workflow_state": "replacement",
  "inventory_movement_id": "movement-uuid",
  "message": "Replacement executed successfully"
}
```

**Error Responses**:
- `404 Not Found` - Warranty not found
- `404 Not Found` - Replacement asset not found
- `400 Bad Request` - Warranty not in `approved` state
- `400 Bad Request` - Replacement asset not `in_stock`
- `400 Bad Request` - Replacement asset wrong product type
- `500 Internal Server Error` - Transaction failed

### Validation Logic

```rust
// 1. Verify warranty exists and is in approved state
let warranty = repo::get_warranty(pool, warranty_id)
    .await?
    .ok_or(WarrantyError::NotFound)?;

let instance = workflow_service::get_instance(pool, warranty.workflow_instance_id).await?;
let state = workflow_service::get_state(pool, instance.current_state_id).await?;

if state.key != "approved" {
    return Err(WarrantyError::InvalidState(
        "Replacement can only be executed from approved state"
    ));
}

// 2. Verify replacement asset exists
let replacement_asset = inventory_repo::get_asset_by_id(pool, replacement_asset_id)
    .await?
    .ok_or(WarrantyError::ReplacementAssetNotFound)?;

// 3. Verify replacement asset is in_stock
if replacement_asset.status != AssetStatus::InStock {
    return Err(WarrantyError::ReplacementAssetNotAvailable(
        format!("Asset status: {:?}", replacement_asset.status)
    ));
}

// 4. Verify replacement asset is same product
let old_asset = inventory_repo::get_asset_by_id(pool, warranty.asset_id).await?;
if replacement_asset.product_id != old_asset.product_id {
    return Err(WarrantyError::ProductMismatch(
        "Replacement asset must be same product type"
    ));
}

// 5. Verify replacement asset is at same outlet (or can be transferred)
if replacement_asset.outlet_id != warranty.outlet_id {
    // Could auto-transfer or require manual transfer first
    return Err(WarrantyError::AssetLocationMismatch(
        "Replacement asset must be at same outlet"
    ));
}
```

### Expected DB Mutations (Atomic Transaction)

**CRITICAL**: All mutations must occur in a single database transaction.

```rust
let mut tx = pool.begin().await?;

// 1. Update old asset
sqlx::query!(
    "UPDATE assets SET status = 'scrapped', updated_at = NOW() WHERE id = $1",
    warranty.asset_id.0
).execute(&mut *tx).await?;

// 2. Update new asset
sqlx::query!(
    "UPDATE assets SET status = 'sold', outlet_id = $1, updated_at = NOW() WHERE id = $2",
    warranty.outlet_id.0,
    replacement_asset_id.0
).execute(&mut *tx).await?;

// 3. Create inventory movement record
let movement_id = Uuid::new_v4();
sqlx::query!(
    "INSERT INTO inventory_movements (id, asset_id, movement_type, from_outlet_id, to_outlet_id, notes, created_at)
     VALUES ($1, $2, 'replacement', $3, $3, $4, NOW())",
    movement_id,
    replacement_asset_id.0,
    warranty.outlet_id.0,
    notes
).execute(&mut *tx).await?;

// 4. Update warranty record
sqlx::query!(
    "UPDATE warranties SET notes = $1, updated_at = NOW() WHERE id = $2",
    format!("Replacement: {} -> {}", warranty.asset_id.0, replacement_asset_id.0),
    warranty_id.0
).execute(&mut *tx).await?;

// 5. Transition workflow (using transaction)
// NOTE: workflow_service::transition uses pool, not tx
// Need to add transaction support to workflow service OR
// accept potential inconsistency (workflow transition after commit)

tx.commit().await?;

// 6. Transition workflow (after commit - potential race condition)
let transition_req = TransitionInstanceRequest {
    action_key: "replace".to_string(),
    org_id: None,
};
workflow_service::transition(pool, warranty.workflow_instance_id, transition_req, actor).await?;
```

**Transaction Concern**: The workflow transition happens outside the transaction. This creates a potential inconsistency if the transition fails. **Recommendation**: Add transaction support to `workflow_service::transition` or implement compensating transaction logic.

### Implementation Location

**File**: [src/warranty/api.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/api.rs)

**Handler Function**:
```rust
pub async fn execute_replacement(
    pool: web::Data<PgPool>,
    id: web::Path<WarrantyId>,
    req: ValidatedJson<ExecuteReplacementRequest>,
    http_req: HttpRequest,
) -> Result<HttpResponse, WarrantyError>
```

**Service Function** ([src/warranty/service.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/service.rs)):
```rust
pub async fn execute_replacement(
    pool: &PgPool,
    warranty_id: WarrantyId,
    req: ExecuteReplacementRequest,
    actor: Option<UserId>,
) -> Result<ExecuteReplacementResponse, WarrantyError>
```

**Route Registration** (`src/warranty/api.rs::configure`):
```rust
.service(
    web::resource("/{id}/execute-replacement")
        .route(web::post().to(execute_replacement))
        .wrap(PermissionGuard::new(PermissionKey::WarrantyWrite)),
)
```

---

## Implementation Checklist

### Route 1: Create Warranty from Complaint

- [ ] Define `CreateWarrantyFromComplaintRequest` model
- [ ] Add handler in [complaint/api.rs](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs)
- [ ] Add service method in [complaint/service.rs](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/service.rs)
- [ ] Add repo method `get_warranty_by_complaint_id` in [warranty/repo.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/repo.rs)
- [ ] Add validation logic (6 checks)
- [ ] Register route in `complaint/api.rs::configure`
- [ ] Add integration test
- [ ] Update API documentation

### Route 2: Update Test Report

- [ ] Define `UpdateTestReportRequest` model
- [ ] Add handler in [warranty/api.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/api.rs)
- [ ] Add service method in [warranty/service.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/service.rs)
- [ ] Add repo method `update_test_report` in [warranty/repo.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/repo.rs)
- [ ] Add state validation logic
- [ ] Register route in `warranty/api.rs::configure`
- [ ] Add integration test
- [ ] Update API documentation

### Route 3: Execute Replacement

- [ ] Define `ExecuteReplacementRequest` model
- [ ] Define `ExecuteReplacementResponse` model
- [ ] Add handler in [warranty/api.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/api.rs)
- [ ] Add service method in [warranty/service.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/service.rs)
- [ ] Add repo method `execute_replacement_tx` in [warranty/repo.rs](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/repo.rs)
- [ ] Implement atomic transaction logic
- [ ] Add validation logic (5 checks)
- [ ] Register route in `warranty/api.rs::configure`
- [ ] Add integration test
- [ ] Update API documentation
- [ ] **CRITICAL**: Add transaction support to workflow service OR implement compensating logic

---

## Testing Requirements

### Unit Tests

Each route requires:
1. Happy path test
2. Validation error tests (each validation rule)
3. Not found error test
4. Permission error test

### Integration Tests

Each route requires:
1. E2E test with real database
2. Transaction rollback test (for route 3)
3. Concurrent request test
4. Idempotency test (where applicable)

### Test Data

Seed data required for integration tests:
- Users (admin, RM, engineer)
- Organization + Outlet
- Product (with warranty_months)
- Assets (old + new)
- Complaint (resolved, request_type=replacement)
- Workflow definition (warranty_claim)

---

## Estimated Implementation Effort

| Route | Complexity | Estimated Time |
|-------|-----------|----------------|
| Create Warranty from Complaint | Medium | 4-6 hours |
| Update Test Report | Low | 2-3 hours |
| Execute Replacement | High | 8-10 hours |
| **Total** | | **14-19 hours** |

**Additional Time**:
- Integration tests: 4-6 hours
- Documentation: 2-3 hours
- Code review + fixes: 2-4 hours

**Grand Total**: **22-32 hours** (3-4 days)

---

## Dependencies

### External Dependencies
- None (all using existing modules)

### Internal Dependencies
- `workflow_service` - Needs transaction support for route 3
- `inventory_repo` - Existing methods sufficient
- `audit` - Existing methods sufficient

### Database Schema Changes
- None required (all tables exist)

---

## Risks & Mitigation

### Risk 1: Transaction Consistency (Route 3)
**Risk**: Workflow transition happens outside transaction, potential inconsistency

**Mitigation**:
- Option A: Add transaction support to `workflow_service::transition`
- Option B: Implement compensating transaction (rollback assets if workflow fails)
- Option C: Use saga pattern with event sourcing

**Recommendation**: Option A (cleanest solution)

### Risk 2: Concurrent Replacements
**Risk**: Two users execute replacement simultaneously for same warranty

**Mitigation**:
- Use database-level locking: `SELECT ... FOR UPDATE`
- Add unique constraint: [warranties(workflow_instance_id)](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/service.rs#63-73) already unique
- Check workflow state in transaction

### Risk 3: Asset Availability
**Risk**: Replacement asset sold/transferred between validation and execution

**Mitigation**:
- Perform all validations inside transaction
- Use `SELECT ... FOR UPDATE` on replacement asset
- Return clear error if asset no longer available

---

## Success Criteria

1. All 3 routes implemented and tested
2. 100% test coverage for new code
3. No breaking changes to existing APIs
4. Transaction consistency guaranteed for route 3
5. API documentation updated
6. E2E test scenario passes (see main report)
