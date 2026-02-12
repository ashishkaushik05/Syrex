# E2E Replacement Workflow Validation Report

## Executive Summary

**Status**: ⚠️ **Partial Implementation - Critical Gaps Identified**

The Syrex backend has foundational components for handling replacements (Complaint module, Warranty module, Workflow engine, Attachment system), but **lacks a complete end-to-end replacement workflow**. The business domain documents describe a replacement lifecycle, but the implementation is fragmented across separate modules without integration.

---

## 1. Business Domain Analysis

### Expected Replacement Flow (from business_domain.md)

```
Customer Complaint (request_type: replacement)
  ↓
Warranty Claim Creation
  ↓
Workflow: Initiated → Received → Testing → Approved/Rejected → Replacement → Closed
```

### Key Business Rules

1. **Warranty is workflow-driven** - All state transitions MUST go through workflow engine
2. **Complaint may convert to Warranty** - Complaints with `request_type: replacement` should trigger warranty creation
3. **Asset lifecycle integration** - Replacements affect inventory (old asset scrapped, new asset issued)

---

## 2. Existing Implementation Analysis

### 2.1 Complaint Module ✅ (Mostly Complete)

**Routes**: `/api/v1/complaints`

| HTTP Method | Endpoint | Purpose | Exists |
|------------|----------|---------|--------|
| POST | `/complaints` | Create complaint | ✅ [complaint/api.rs:L38-40](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#L38-40) |
| GET | `/complaints` | List complaints | ✅ [complaint/api.rs:L32-36](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#L32-36) |
| GET | `/complaints/{id}` | Get complaint | ✅ [complaint/api.rs:L46-50](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#L46-50) |
| PATCH | `/complaints/{id}` | Update complaint | ✅ [complaint/api.rs:L51-55](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#L51-55) |
| PATCH | `/complaints/{id}/assign` | Assign engineer | ✅ [complaint/api.rs:L58-61](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#L58-61) |
| PATCH | `/complaints/{id}/resolve` | Resolve complaint | ✅ [complaint/api.rs:L63-66](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#L63-66) |
| PATCH | `/complaints/{id}/reject` | Reject complaint | ✅ [complaint/api.rs:L68-71](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#L68-71) |
| PATCH | `/complaints/{id}/close` | Close complaint | ✅ [complaint/api.rs:L73-76](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#L73-76) |

**State Machine** (Implemented in [complaint/service.rs](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/service.rs)):

```
Open → Investigating → Assigned → Resolved → Closed
  ↓
Rejected (terminal)
```

**Data Model** ([complaint/models.rs:L12-41](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/models.rs#L12-41)):
- `request_type: ComplaintRequestType` - Includes `Replacement` enum value ✅
- `status: ComplaintStatus` - State machine tracking ✅
- `assigned_engineer: Option<Uuid>` - Engineer assignment ✅

**Validation**:
- Asset existence check ✅ ([complaint/service.rs:L40-42](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/service.rs#L40-42))
- Asset not scrapped check ✅ ([complaint/service.rs:L44-46](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/service.rs#L44-46))
- State transition validation ✅ (enforced in service layer)

---

### 2.2 Warranty Module ✅ (Workflow-Driven)

**Routes**: `/api/v1/warranties`

| HTTP Method | Endpoint | Purpose | Exists |
|------------|----------|---------|--------|
| POST | `/warranties` | Create warranty | ✅ [warranty/api.rs:L84-88](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/api.rs#L84-88) |
| GET | `/warranties` | List warranties | ✅ [warranty/api.rs:L79-83](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/api.rs#L79-83) |
| GET | `/warranties/{id}` | Get warranty | ✅ [warranty/api.rs:L92-96](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/api.rs#L92-96) |
| POST | `/warranties/{id}/transition` | Transition warranty state | ✅ [warranty/api.rs:L100-103](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/api.rs#L100-103) |

**Workflow Definition** (Seeded in [migrations/20260201193000_create_warranty_schema.sql:L29-71](file:///home/ashish/Documents/code/Syrex/backend/migrations/20260201193000_create_warranty_schema.sql#L29-71)):

```
created → inspection → approved/rejected → replacement → completed
                          ↓
                      cancelled (terminal)
```

**Actions**:
- `start_inspection` (created → inspection)
- `approve` (inspection → approved)
- [reject](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs#203-217) (inspection → rejected)
- `replace` (approved → replacement)
- `complete` (replacement → completed)
- `cancel` (any → cancelled)

**Data Model** ([warranty/models.rs:L5-24](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/models.rs#L5-24)):
- `workflow_instance_id: WorkflowInstanceId` - Links to workflow engine ✅
- `complaint_id: Option<ComplaintId>` - Optional link to complaint ✅
- `test_report: Option<serde_json::Value>` - Diagnostic data ✅

---

### 2.3 Workflow Engine ✅ (Generic State Machine)

**Routes**: `/api/v1/workflow`

| HTTP Method | Endpoint | Purpose | Exists |
|------------|----------|---------|--------|
| POST | `/workflow/definitions` | Create workflow definition | ✅ [workflow/api.rs:L193](file:///home/ashish/Documents/code/Syrex/backend/src/workflow/api.rs#L193) |
| GET | `/workflow/definitions` | List definitions | ✅ [workflow/api.rs:L194](file:///home/ashish/Documents/code/Syrex/backend/src/workflow/api.rs#L194) |
| POST | `/workflow/instances` | Create workflow instance | ✅ [workflow/api.rs:L218](file:///home/ashish/Documents/code/Syrex/backend/src/workflow/api.rs#L218) |
| POST | `/workflow/instances/{id}/transition` | Transition instance | ✅ [workflow/api.rs:L228-230](file:///home/ashish/Documents/code/Syrex/backend/src/workflow/api.rs#L228-230) |
| GET | `/workflow/instances/{id}/history` | Get transition history | ✅ [workflow/api.rs:L233-236](file:///home/ashish/Documents/code/Syrex/backend/src/workflow/api.rs#L233-236) |

**Database Schema** ([migrations/20260201184006_create_workflow_engine.sql](file:///home/ashish/Documents/code/Syrex/backend/migrations/20260201184006_create_workflow_engine.sql)):
- `workflow_definitions` - Workflow templates ✅
- `workflow_states` - State definitions ✅
- `workflow_transitions` - Valid state transitions ✅
- `workflow_instances` - Active workflow instances ✅

---

### 2.4 Attachment Module ✅ (File Upload System)

**Routes**: `/api/v1/attachments`

| HTTP Method | Endpoint | Purpose | Exists |
|------------|----------|---------|--------|
| POST | `/attachments/presign` | Get presigned upload URL | ✅ [attachment/api.rs:L33-36](file:///home/ashish/Documents/code/Syrex/backend/src/attachment/api.rs#L33-36) |
| POST | `/attachments` | Finalize attachment | ✅ [attachment/api.rs:L38-41](file:///home/ashish/Documents/code/Syrex/backend/src/attachment/api.rs#L38-41) |
| GET | `/attachments/{id}/download` | Get download URL | ✅ [attachment/api.rs:L22-25](file:///home/ashish/Documents/code/Syrex/backend/src/attachment/api.rs#L22-25) |
| GET | `/attachments/entity/{type}/{id}` | List entity attachments | ✅ [attachment/api.rs:L27-30](file:///home/ashish/Documents/code/Syrex/backend/src/attachment/api.rs#L27-30) |
| DELETE | `/attachments/{id}` | Delete attachment | ✅ [attachment/api.rs:L44-47](file:///home/ashish/Documents/code/Syrex/backend/src/attachment/api.rs#L44-47) |

**Supported Entity Types** ([business/metadata.rs:L152-160](file:///home/ashish/Documents/code/Syrex/backend/src/business/metadata.rs#L152-160)):
- [Complaint](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/models.rs#13-42) ✅
- [Warranty](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/models.rs#6-25) ✅
- [Asset](file:///home/ashish/Documents/code/Syrex/backend/src/inventory/models.rs#10-22) ✅
- [Outlet](file:///home/ashish/Documents/code/Syrex/backend/src/business/metadata.rs#57-58) ✅

---

## 3. Critical Gaps Identified

### 3.1 Missing Integration: Complaint → Warranty ❌

**Problem**: No automated flow to convert a complaint with `request_type: replacement` into a warranty claim.

**Current State**:
- Complaints can be created with `request_type: replacement` ✅
- Warranties can be created independently ✅
- **BUT**: No route or service method to create a warranty FROM a complaint ❌

**Expected Behavior**:
When a complaint with `request_type: replacement` is resolved, the system should:
1. Validate warranty eligibility (purchase date, warranty expiry)
2. Create a warranty record linked to the complaint
3. Initialize warranty workflow in `created` state
4. Transfer relevant data (customer info, asset_id, diagnostic data)

**Missing Route**:
```
POST /api/v1/complaints/{id}/create-warranty
```

**Required Implementation**:
- File: [src/complaint/api.rs](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/api.rs)
- Handler: `create_warranty_from_complaint`
- Service: `src/complaint/service.rs::create_warranty_from_complaint`
- Validation: Check complaint status, asset warranty eligibility
- Side effects: Create warranty record, link complaint_id

---

### 3.2 Missing Route: Update Diagnostic Data ❌

**Problem**: No dedicated endpoint to update `test_report` field in warranties.

**Current State**:
- Warranty model has `test_report: Option<serde_json::Value>` field ✅
- No route to update this field ❌

**Expected Behavior**:
Service engineers should be able to upload diagnostic test results during the `inspection` state.

**Missing Route**:
```
PATCH /api/v1/warranties/{id}/test-report
```

**Required Payload**:
```json
{
  "test_report": {
    "voltage": "12.4V",
    "load_test": "failed",
    "visual_inspection": "sulfation detected",
    "recommendation": "replacement"
  }
}
```

---

### 3.3 Missing Route: Replacement Execution ❌

**Problem**: No route to execute the actual replacement (issue new asset, scrap old asset).

**Current State**:
- Warranty workflow has `replace` action (approved → replacement) ✅
- No implementation of replacement logic ❌

**Expected Behavior**:
When warranty transitions to `replacement` state:
1. Verify replacement asset availability in inventory
2. Update old asset status to `Scrapped`
3. Create inventory movement record (Replacement type)
4. Issue new asset to customer
5. Record replacement in warranty

**Missing Route**:
```
POST /api/v1/warranties/{id}/execute-replacement
```

**Required Payload**:
```json
{
  "replacement_asset_id": "uuid",
  "replacement_reason": "sulfation",
  "notes": "Replaced under warranty"
}
```

**Required Implementation**:
- Validate warranty is in `approved` state
- Check replacement asset exists and is `in_stock`
- Update old asset: `status = scrapped`
- Update new asset: `status = sold`, `outlet_id = warranty.outlet_id`
- Create inventory movement record
- Transition warranty workflow: `replace` action
- Update warranty: link `replacement_asset_id`

---

### 3.4 Incomplete Validation: Warranty Eligibility ⚠️

**Problem**: Warranty creation doesn't validate warranty expiry.

**Current Implementation** ([warranty/service.rs:L10-61](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/service.rs#L10-61)):
- Creates warranty with `purchase_date` and `warranty_expiry` ✅
- **Does NOT validate** that `warranty_expiry > current_date` ❌

**Required Fix**:
Add validation in [create_warranty](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/repo.rs#5-45):
```rust
if req.warranty_expiry < chrono::Utc::now().date_naive() {
    return Err(WarrantyError::WarrantyExpired);
}
```

---

### 3.5 Missing Audit Trail for Warranty Transitions ⚠️

**Problem**: Workflow transitions are logged in `workflow_instance_history`, but not in the main audit log.

**Current State**:
- Workflow engine records transitions in `workflow_instance_history` ✅
- Complaint state changes are audited ([complaint/service.rs:L152-176](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/service.rs#L152-176)) ✅
- Warranty transitions are NOT audited ❌

**Required Fix**:
Update `warranty/service.rs::transition` to call `audit::record` after workflow transition.

---

## 4. Complete E2E Test Scenario

### 4.1 Seed Data Required

```sql
-- Users
INSERT INTO users (id, phone, name, role) VALUES
  ('admin-uuid', '919876543210', 'Admin User', 'admin'),
  ('rm-uuid', '919876543211', 'Regional Manager', 'manager'),
  ('engineer-uuid', '919876543212', 'Service Engineer', 'engineer'),
  ('customer-uuid', '919876543213', 'Customer', 'customer');

-- Organization
INSERT INTO organizations (id, name, type) VALUES
  ('org-uuid', 'Test Organization', 'company');

-- Outlet
INSERT INTO outlets (id, name, type, organization_id) VALUES
  ('outlet-uuid', 'Test Outlet', 'dealer', 'org-uuid');

-- Product (SKU)
INSERT INTO products (id, sku, name, category, warranty_months) VALUES
  ('product-uuid', 'BAT-001', 'Test Battery', 'inverter_battery', 36);

-- Assets
INSERT INTO assets (id, product_id, serial_number, status, condition, outlet_id) VALUES
  ('old-asset-uuid', 'product-uuid', 'SN-OLD-001', 'sold', 'used', 'outlet-uuid'),
  ('new-asset-uuid', 'product-uuid', 'SN-NEW-001', 'in_stock', 'new', 'outlet-uuid');
```

### 4.2 Complete Replacement Flow

#### Step 1: Customer Creates Complaint ✅

**Endpoint**: `POST /api/v1/complaints`

**Request**:
```json
{
  "asset_id": "old-asset-uuid",
  "outlet_id": "outlet-uuid",
  "customer_name": "John Doe",
  "customer_phone": "9876543210",
  "description": "Battery not holding charge",
  "request_type": "replacement"
}
```

**Expected Response**: `201 Created`
```json
{
  "id": "complaint-uuid",
  "status": "open",
  "request_type": "replacement",
  ...
}
```

**DB Mutation**:
- [complaints](file:///home/ashish/Documents/code/Syrex/backend/src/complaint/service.rs#64-79) table: New row with `status = 'open'`

---

#### Step 2: RM Assigns Engineer ✅

**Endpoint**: `PATCH /api/v1/complaints/{complaint-uuid}/assign`

**Request**:
```json
{
  "assigned_asi": "rm-uuid",
  "assigned_engineer": "engineer-uuid"
}
```

**Expected Response**: `200 OK`
```json
{
  "id": "complaint-uuid",
  "status": "assigned",
  "assigned_engineer": "engineer-uuid",
  ...
}
```

**DB Mutation**:
- `complaints.status` → `'assigned'`
- `complaints.assigned_engineer` → `'engineer-uuid'`

**State Transition**: `Open` → `Assigned` ✅

---

#### Step 3: Engineer Uploads Images ✅

**Endpoint 1**: `POST /api/v1/attachments/presign`

**Request**:
```json
{
  "file_name": "battery_damage.jpg",
  "mime_type": "image/jpeg",
  "file_size": 524288
}
```

**Expected Response**: `200 OK`
```json
{
  "upload_url": "https://minio.example.com/presigned-url",
  "file_key": "attachments/uuid/battery_damage.jpg"
}
```

**Endpoint 2**: Upload to presigned URL (external to API)

**Endpoint 3**: `POST /api/v1/attachments`

**Request**:
```json
{
  "entity_type": "complaint",
  "entity_id": "complaint-uuid",
  "file_key": "attachments/uuid/battery_damage.jpg",
  "file_name": "battery_damage.jpg",
  "mime_type": "image/jpeg",
  "file_size": 524288
}
```

**Expected Response**: `201 Created`

**DB Mutation**:
- `attachments` table: New row linked to complaint

---

#### Step 4: Engineer Resolves Complaint ✅

**Endpoint**: `PATCH /api/v1/complaints/{complaint-uuid}/resolve`

**Request**: (No body required)

**Expected Response**: `200 OK`
```json
{
  "id": "complaint-uuid",
  "status": "resolved",
  ...
}
```

**DB Mutation**:
- `complaints.status` → `'resolved'`
- `audit_logs` table: New audit entry

**State Transition**: `Assigned` → `Resolved` ✅

---

#### Step 5: Create Warranty from Complaint ❌ **MISSING ROUTE**

**Expected Endpoint**: `POST /api/v1/complaints/{complaint-uuid}/create-warranty`

**Expected Request**:
```json
{
  "purchase_date": "2023-01-15",
  "warranty_expiry": "2026-01-15"
}
```

**Expected Response**: `201 Created`
```json
{
  "id": "warranty-uuid",
  "complaint_id": "complaint-uuid",
  "workflow_instance_id": "workflow-instance-uuid",
  "asset_id": "old-asset-uuid",
  ...
}
```

**Expected DB Mutations**:
- [warranties](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/service.rs#63-73) table: New row
- `workflow_instances` table: New instance in `created` state
- `complaints.status` → `'closed'` (optional)

**Current Workaround**: Manually create warranty via `POST /api/v1/warranties` (loses complaint linkage)

---

#### Step 6: RM Starts Inspection ✅

**Endpoint**: `POST /api/v1/warranties/{warranty-uuid}/transition`

**Request**:
```json
{
  "action_key": "start_inspection"
}
```

**Expected Response**: `200 OK`

**DB Mutation**:
- `workflow_instances.current_state_id` → `inspection` state
- `workflow_instance_history`: New transition record

**Workflow Transition**: `created` → `inspection` ✅

---

#### Step 7: Engineer Updates Test Report ❌ **MISSING ROUTE**

**Expected Endpoint**: `PATCH /api/v1/warranties/{warranty-uuid}/test-report`

**Expected Request**:
```json
{
  "test_report": {
    "voltage": "11.8V",
    "load_test": "failed",
    "sulfation": true,
    "recommendation": "replacement"
  }
}
```

**Expected Response**: `200 OK`

**Expected DB Mutation**:
- `warranties.test_report` → JSON value

**Current Workaround**: None - field cannot be updated after creation

---

#### Step 8: RM Approves Replacement ✅

**Endpoint**: `POST /api/v1/warranties/{warranty-uuid}/transition`

**Request**:
```json
{
  "action_key": "approve"
}
```

**Expected Response**: `200 OK`

**DB Mutation**:
- `workflow_instances.current_state_id` → `approved` state

**Workflow Transition**: `inspection` → `approved` ✅

---

#### Step 9: Execute Replacement ❌ **MISSING ROUTE**

**Expected Endpoint**: `POST /api/v1/warranties/{warranty-uuid}/execute-replacement`

**Expected Request**:
```json
{
  "replacement_asset_id": "new-asset-uuid",
  "replacement_reason": "sulfation",
  "notes": "Replaced under warranty"
}
```

**Expected Response**: `200 OK`

**Expected DB Mutations**:
- [assets](file:///home/ashish/Documents/code/Syrex/backend/src/inventory/service.rs#177-194) (old): [status](file:///home/ashish/Documents/code/Syrex/backend/src/auth/errors.rs#67-79) → `'scrapped'`
- [assets](file:///home/ashish/Documents/code/Syrex/backend/src/inventory/service.rs#177-194) (new): [status](file:///home/ashish/Documents/code/Syrex/backend/src/auth/errors.rs#67-79) → `'sold'`, `outlet_id` → `outlet-uuid`
- `inventory_movements`: New replacement record
- `workflow_instances.current_state_id` → `replacement` state
- [warranties](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/service.rs#63-73): Link `replacement_asset_id`

**Current Workaround**: Manually update assets via inventory API (no atomic transaction)

---

#### Step 10: Complete Warranty ✅

**Endpoint**: `POST /api/v1/warranties/{warranty-uuid}/transition`

**Request**:
```json
{
  "action_key": "complete"
}
```

**Expected Response**: `200 OK`

**DB Mutation**:
- `workflow_instances.current_state_id` → `completed` state (terminal)

**Workflow Transition**: `replacement` → `completed` ✅

---

## 5. Missing Routes Summary

| Route | HTTP Method | Purpose | Priority | Reason |
|-------|------------|---------|----------|--------|
| `/complaints/{id}/create-warranty` | POST | Convert complaint to warranty | **CRITICAL** | Core business flow |
| `/warranties/{id}/test-report` | PATCH | Update diagnostic data | **HIGH** | Engineer workflow |
| `/warranties/{id}/execute-replacement` | POST | Execute asset replacement | **CRITICAL** | Core business logic |

---

## 6. Recommendations

### 6.1 Immediate Actions (Critical)

1. **Implement Complaint → Warranty Conversion**
   - Add route: `POST /api/v1/complaints/{id}/create-warranty`
   - Validate: complaint status, warranty eligibility
   - Link: Set `warranty.complaint_id`

2. **Implement Replacement Execution**
   - Add route: `POST /api/v1/warranties/{id}/execute-replacement`
   - Atomic transaction: Update old asset, new asset, inventory, workflow
   - Validate: Asset availability, warranty state

3. **Add Warranty Eligibility Validation**
   - Check `warranty_expiry > current_date` in [create_warranty](file:///home/ashish/Documents/code/Syrex/backend/src/warranty/repo.rs#5-45)
   - Return clear error if expired

### 6.2 High Priority Enhancements

4. **Add Test Report Update Route**
   - Add route: `PATCH /api/v1/warranties/{id}/test-report`
   - Validate: Warranty in `inspection` state
   - Update: `test_report` JSONB field

5. **Add Audit Trail for Warranty Transitions**
   - Call `audit::record` in `warranty::transition`
   - Log actor, old state, new state

### 6.3 Future Improvements

6. **Automated Warranty Creation**
   - When complaint with `request_type: replacement` is resolved
   - Auto-create warranty if asset is under warranty
   - Notify RM for approval

7. **Inventory Integration**
   - Validate replacement asset availability before approval
   - Reserve replacement asset during `approved` state
   - Auto-release if warranty cancelled

8. **Notification System**
   - Notify customer when warranty created
   - Notify engineer when assigned
   - Notify RM when inspection complete

---

## 7. Conclusion

### Current State
- ✅ Complaint module: Fully functional
- ✅ Warranty module: Workflow-driven, but incomplete
- ✅ Workflow engine: Generic and extensible
- ✅ Attachment system: Fully functional
- ❌ **Integration**: Missing critical routes to connect modules

### Blockers
1. No automated complaint → warranty conversion
2. No replacement execution logic
3. No test report update mechanism

### Next Steps
1. Implement 3 missing routes (see Section 5)
2. Add warranty eligibility validation
3. Add audit trail for warranty transitions
4. Create E2E integration tests

**Estimated Effort**: 3-5 days for critical routes + validation + tests
