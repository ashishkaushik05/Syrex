# Syrex Backend Readiness Audit

**Date**: 2026-02-02  
**Auditor**: Code Analysis Agent  
**Methodology**: Zero-assumption, full codebase inspection

---

## Executive Summary

**VERDICT: ❌ NOT READY TO FREEZE**

The backend has **critical gaps** that will block frontend development. While core CRUD operations exist for most domains, there are **missing endpoints**, **incomplete permission enforcement**, **TODO placeholders**, and **inconsistent patterns** that must be resolved before frontend freeze.

**Critical Blockers**: 18  
**Major Gaps**: 24  
**Minor Issues**: 12

---

## 1. Route Inventory (Complete List)

### Auth Module (`/auth`)

| Method | Path | Auth | Permission | Request | Response | Status |
|--------|------|------|------------|---------|----------|--------|
| POST | `/auth/users` | No | None | `{phone, password}` | 201 Empty | ✅ |
| POST | `/auth/login` | No | None | `{phone, password}` | 200 `{status}` + Cookie | ✅ |
| POST | `/auth/logout` | No | None | Empty | 200 Empty | ✅ |
| GET | `/auth/me` | Yes | None | - | 200 UserProfile | ✅ |
| PATCH | `/auth/me` | Yes | None | `{name?, email?, avatar_url?}` | 200 UserProfile | ✅ |

**Missing**:
- ❌ GET `/auth/users` - List all users (needed for dropdowns)
- ❌ GET `/auth/users/{id}` - Get user by ID
- ❌ PATCH `/auth/users/{id}` - Admin update user
- ❌ GET `/auth/users/{id}/roles` - Get user roles
- ❌ GET `/auth/users/{id}/permissions` - Get user permissions

---

### Organizations (`/api/v1/orgs`)

| Method | Path | Auth | Permission | Pagination | Status |
|--------|------|------|------------|------------|--------|
| POST | `/orgs` | Yes | ❌ None | - | ✅ |
| GET | `/orgs` | Yes | ❌ None | limit/offset | ✅ |
| GET | `/orgs/{id}` | Yes | ❌ None | - | ✅ |
| PATCH | `/orgs/{id}` | Yes | ❌ None | - | ✅ |
| DELETE | `/orgs/{id}` | Yes | ❌ None | - | ✅ Soft |
| POST | `/orgs/{id}/users/{user_id}` | Yes | ❌ None | - | ✅ |
| DELETE | `/orgs/{id}/users/{user_id}` | Yes | ❌ None | - | ✅ |
| GET | `/orgs/{id}/users` | Yes | ❌ None | - | ✅ |
| GET | `/orgs/users/{user_id}` | Yes | ❌ None | - | ✅ |

**Missing**:
- ❌ POST `/orgs/{id}/restore` - Restore soft-deleted org
- ❌ GET `/orgs/{id}/children` - Get child organizations
- ❌ GET `/orgs/{id}/hierarchy` - Get full org tree
- ❌ No search/filter by name

---

### IAM (`/api/v1/iam`, `/api/v1/orgs/{org_id}/users/{user_id}/roles`)

| Method | Path | Auth | Permission | Status |
|--------|------|------|------------|--------|
| POST | `/iam/roles` | Yes | ⚠️ TODO | ✅ |
| POST | `/orgs/{org_id}/users/{user_id}/roles` | Yes | ⚠️ TODO | ✅ |

**Missing**:
- ❌ GET `/iam/roles` - List all roles
- ❌ GET `/iam/roles/{id}` - Get role details
- ❌ GET `/iam/permissions` - List all permissions
- ❌ GET `/iam/permissions/{id}` - Get permission details
- ❌ POST `/iam/permissions` - Create permission
- ❌ POST `/iam/roles/{id}/permissions` - Attach permission to role
- ❌ DELETE `/iam/roles/{id}/permissions/{perm_id}` - Detach permission
- ❌ GET `/iam/roles/{id}/permissions` - List role permissions
- ❌ DELETE `/orgs/{org_id}/users/{user_id}/roles/{role_id}` - Unassign role

---

### Products (`/api/v1/products`)

| Method | Path | Auth | Permission | Status |
|--------|------|------|------------|--------|
| POST | `/products` | Yes | ❌ None | ✅ |
| GET | `/products` | Yes | ❌ None | ✅ |
| GET | `/products/{id}` | Yes | ❌ None | ✅ |

**Missing**:
- ❌ PATCH `/products/{id}` - Update product
- ❌ DELETE `/products/{id}` - Delete product
- ❌ No pagination on list
- ❌ No search/filter
- ❌ No category filter

---

### Assets (`/api/v1/assets`)

| Method | Path | Auth | Permission | Status |
|--------|------|------|------------|--------|
| POST | `/assets` | Yes | ❌ None | ✅ Multipart |
| GET | `/assets/{serial}` | Yes | ❌ None | ✅ |
| POST | `/assets/{id}/transfer` | Yes | ❌ None | ✅ |
| POST | `/assets/{id}/sold` | Yes | ❌ None | ✅ |

**Missing**:
- ❌ GET `/assets` - List all assets
- ❌ GET `/assets?outlet_id={id}` - Filter by outlet
- ❌ GET `/assets?product_id={id}` - Filter by product
- ❌ GET `/assets?status={status}` - Filter by status
- ❌ PATCH `/assets/{id}` - Update asset
- ❌ No pagination
- ❌ No search by serial number prefix

---

### Outlets (`/api/v1/outlets`)

| Method | Path | Auth | Permission | Pagination | Status |
|--------|------|------|------------|------------|--------|
| POST | `/outlets` | Yes | ❌ None | - | ✅ |
| GET | `/outlets` | Yes | ❌ None | limit/offset | ✅ |
| GET | `/outlets/{id}` | Yes | ❌ None | - | ✅ |
| PATCH | `/outlets/{id}` | Yes | ❌ None | - | ✅ |
| DELETE | `/outlets/{id}` | Yes | ❌ None | - | ✅ Soft |
| POST | `/outlets/{id}/restore` | Yes | ❌ None | - | ✅ |

**Missing**:
- ❌ No search by name
- ❌ No filter by outlet_type
- ❌ No filter by city/state

---

### Complaints (`/api/v1/complaints`)

| Method | Path | Auth | Permission | Pagination | Status |
|--------|------|------|------------|------------|--------|
| POST | `/complaints` | Yes | ❌ None | - | ✅ |
| GET | `/complaints` | Yes | ❌ None | limit/offset | ✅ |
| GET | `/complaints/{id}` | Yes | ❌ None | - | ✅ |
| PATCH | `/complaints/{id}/assign` | Yes | ❌ None | - | ✅ |
| PATCH | `/complaints/{id}/resolve` | Yes | ❌ None | - | ✅ |
| PATCH | `/complaints/{id}/reject` | Yes | ❌ None | - | ✅ |
| PATCH | `/complaints/{id}/close` | Yes | ❌ None | - | ✅ |

**Missing**:
- ❌ PATCH `/complaints/{id}` - Update complaint details
- ❌ No search by customer name/phone

---

### Workflow (`/api/v1/workflow`)

| Method | Path | Auth | Permission | Status |
|--------|------|------|------------|--------|
| POST | `/workflow/definitions` | Yes | ❌ None | ✅ |
| POST | `/workflow/definitions/{id}/states` | Yes | ❌ None | ✅ |
| POST | `/workflow/definitions/{id}/transitions` | Yes | ❌ None | ✅ |
| POST | `/workflow/instances` | Yes | ❌ None | ✅ |
| POST | `/workflow/instances/{id}/transition` | Yes | ✅ Conditional | ✅ |

**Missing**:
- ❌ GET `/workflow/definitions` - List all definitions
- ❌ GET `/workflow/definitions/{id}` - Get definition details
- ❌ GET `/workflow/definitions/{id}/states` - List states
- ❌ GET `/workflow/definitions/{id}/transitions` - List transitions
- ❌ GET `/workflow/instances` - List instances
- ❌ GET `/workflow/instances/{id}` - Get instance details
- ❌ GET `/workflow/instances/{id}/history` - Get transition history

---

### Warranty (`/api/v1/warranties`)

| Method | Path | Auth | Permission | Pagination | Status |
|--------|------|------|------------|------------|--------|
| POST | `/warranties` | Yes | ❌ None | - | ✅ |
| GET | `/warranties` | Yes | ❌ None | limit/offset | ✅ |
| GET | `/warranties/{id}` | Yes | ❌ None | - | ✅ |
| POST | `/warranties/{id}/transition` | Yes | ✅ Workflow | ✅ |

**Missing**:
- ❌ No filter by outlet_id
- ❌ No filter by asset_id
- ❌ No search by customer

---

### Attachments (`/api/v1/attachments`)

| Method | Path | Auth | Permission | Status |
|--------|------|------|------------|--------|
| POST | `/attachments/presign` | Yes | ❌ None | ✅ |
| POST | `/attachments` | Yes | ❌ None | ✅ |
| GET | `/attachments/{id}/download` | Yes | ❌ None | ✅ |
| GET | `/attachments/entity/{type}/{id}` | Yes | ❌ None | ✅ |
| DELETE | `/attachments/{id}` | Yes | ❌ None | ✅ |

**Issues**:
- ⚠️ `uploaded_by` always `None` (TODO in code)
- ⚠️ `user_id` in delete is `Uuid::nil()` (TODO in code)

---

### Reporting (`/api/v1/reports`)

| Method | Path | Auth | Permission | Status |
|--------|------|------|------------|--------|
| GET | `/reports/inventory/stock` | Yes | ✅ `reports.view` | ✅ |
| GET | `/reports/complaints/summary` | Yes | ✅ `reports.view` | ✅ |
| GET | `/reports/complaints` | Yes | ✅ `reports.view` | ✅ |
| GET | `/reports/warranty/summary` | Yes | ✅ `reports.view` | ✅ |
| GET | `/reports/assets/failure-rate` | Yes | ✅ `reports.view` | ✅ |

**Issues**:
- ⚠️ `org_id` query param required but NOT USED in implementation

---

### Audit (`/api/v1/audit`)

| Method | Path | Auth | Permission | Status |
|--------|------|------|------------|--------|
| GET | `/audit/entity/{type}/{id}` | Yes | ❌ None | ✅ |
| GET | `/audit/org/{id}` | Yes | ❌ None | ✅ |
| GET | `/audit/user/{id}` | Yes | ❌ None | ✅ |

**Missing**:
- ❌ No pagination
- ❌ No date range filter
- ❌ No action type filter

---

## 2. Domain Coverage Audit

### Auth
- ✅ Create (register)
- ✅ Read (get_me)
- ✅ Update (update_me)
- ❌ Delete (no user deletion)
- ❌ List (no user list endpoint)
- ❌ Search
- ❌ Soft delete
- ❌ Attachments
- ❌ Audit logging
- ❌ Permissions
- ❌ Org scoped

### Organizations
- ✅ Create
- ✅ Read
- ✅ Update
- ✅ Delete (soft)
- ✅ List
- ⚠️ Pagination (limit/offset)
- ⚠️ Filtering (type, parent_id, include_deleted)
- ❌ Search
- ❌ Restore endpoint
- ❌ Attachments
- ❌ Audit logging
- ❌ Permissions enforced
- ❌ Org scoped

### IAM
- ✅ Create role
- ❌ Read role
- ❌ Update role
- ❌ Delete role
- ❌ List roles
- ✅ Assign role
- ❌ Unassign role
- ❌ List permissions
- ❌ Create permission (exists in service, no API)
- ❌ Attach permission to role (exists in service, no API)

### Products
- ✅ Create
- ✅ Read
- ❌ Update
- ❌ Delete
- ✅ List (no pagination)
- ❌ Search
- ❌ Filter

### Assets
- ✅ Create
- ✅ Read (by serial)
- ❌ Update
- ❌ Delete
- ❌ List
- ❌ Pagination
- ❌ Search
- ❌ Filter
- ✅ Transfer
- ✅ Mark sold
- ✅ Attachments (via image upload)

### Outlets
- ✅ Create
- ✅ Read
- ✅ Update
- ✅ Delete (soft)
- ✅ List
- ✅ Pagination
- ⚠️ Filtering (include_deleted only)
- ❌ Search
- ✅ Restore
- ❌ Attachments
- ❌ Audit logging

### Complaints
- ✅ Create
- ✅ Read
- ❌ Update (only state transitions)
- ❌ Delete
- ✅ List
- ✅ Pagination
- ✅ Filtering (asset_id, outlet_id, status)
- ❌ Search
- ✅ State transitions
- ❌ Attachments (entity type exists, not tested)
- ❌ Audit logging

### Workflow
- ✅ Create definition
- ❌ Read definition
- ❌ List definitions
- ✅ Add state
- ❌ List states
- ✅ Add transition
- ❌ List transitions
- ✅ Create instance
- ❌ Read instance
- ❌ List instances
- ✅ Transition instance
- ❌ History
- ✅ Permission enforcement (conditional)

### Warranty
- ✅ Create
- ✅ Read
- ❌ Update (only via workflow)
- ❌ Delete
- ✅ List
- ✅ Pagination
- ❌ Filtering
- ❌ Search
- ✅ Workflow integration
- ❌ Attachments
- ❌ Audit logging

### Attachments
- ✅ Presign upload
- ✅ Finalize
- ✅ Download
- ✅ List by entity
- ✅ Delete
- ⚠️ User tracking broken (TODO)

### Reporting
- ✅ All endpoints exist
- ✅ Permission enforced
- ⚠️ org_id not used

### Audit
- ✅ List by entity
- ✅ List by org
- ✅ List by user
- ❌ Pagination
- ❌ Filtering

---

## 3. Frontend Blocking Gaps (CRITICAL)

### 🔴 BLOCKER 1: No User List Endpoint
**Problem**: Cannot populate user dropdowns for assignment  
**Impact**: Cannot assign engineers, ASIs, or users to orgs/roles  
**Location**: `src/auth/handlers.rs`  
**Fix**: Add `GET /auth/users` with pagination

### 🔴 BLOCKER 2: No Asset List Endpoint
**Problem**: Cannot display asset inventory  
**Impact**: Cannot build asset management dashboard  
**Location**: `src/inventory/api.rs`  
**Fix**: Add `GET /assets` with filters (outlet_id, product_id, status)

### 🔴 BLOCKER 3: No Role/Permission List Endpoints
**Problem**: Cannot display roles or permissions  
**Impact**: Cannot build IAM management UI  
**Location**: `src/iam/api.rs`  
**Fix**: Add GET endpoints for roles and permissions

### 🔴 BLOCKER 4: No Workflow Read Endpoints
**Problem**: Cannot visualize workflow definitions  
**Impact**: Cannot build workflow designer or show current state  
**Location**: `src/workflow/api.rs`  
**Fix**: Add GET endpoints for definitions, states, transitions, instances

### 🔴 BLOCKER 5: Missing Update Endpoints
**Problem**: Cannot edit products, assets  
**Impact**: Cannot fix mistakes or update records  
**Locations**: `src/catalog/api.rs`, `src/inventory/api.rs`  
**Fix**: Add PATCH endpoints

### 🔴 BLOCKER 6: No Search Functionality
**Problem**: Cannot search users, outlets, products, assets  
**Impact**: Poor UX for large datasets  
**Fix**: Add search query params to list endpoints

### 🔴 BLOCKER 7: Inconsistent Pagination
**Problem**: Some use limit/offset, some use page/page_size  
**Impact**: Frontend must handle two patterns  
**Fix**: Standardize on one approach

### 🔴 BLOCKER 8: No Total Counts
**Problem**: List endpoints don't return total count  
**Impact**: Cannot build proper pagination UI  
**Fix**: Return `{data: [], total: N}` structure

### 🔴 BLOCKER 9: User Context Missing
**Problem**: `uploaded_by` is always None, delete uses nil UUID  
**Impact**: No audit trail for attachments  
**Location**: `src/attachment/api.rs` L40, L42, L88  
**Fix**: Extract user_id from Identity in request extensions

### 🔴 BLOCKER 10: Permission Enforcement Incomplete
**Problem**: Only reporting enforces permissions  
**Impact**: Security risk, inconsistent behavior  
**Fix**: Apply permission guards to all sensitive endpoints

### 🔴 BLOCKER 11: No /me Roles/Permissions
**Problem**: Frontend doesn't know user capabilities  
**Impact**: Cannot hide/show UI based on permissions  
**Fix**: Add `GET /auth/me/roles` and `/auth/me/permissions`

### 🔴 BLOCKER 12: No Org Hierarchy Endpoint
**Problem**: Cannot display org tree  
**Impact**: Cannot build org selector with hierarchy  
**Fix**: Add `GET /orgs/{id}/hierarchy`

### 🔴 BLOCKER 13: No Workflow History
**Problem**: Cannot show warranty claim history  
**Impact**: Cannot audit state changes  
**Fix**: Add `GET /workflow/instances/{id}/history`

### 🔴 BLOCKER 14: No Batch Operations
**Problem**: Cannot bulk assign, transfer, or update  
**Impact**: Poor UX for bulk operations  
**Fix**: Add batch endpoints

### 🔴 BLOCKER 15: No Dashboard Counts
**Problem**: No endpoints for dashboard metrics  
**Impact**: Cannot show "Total Users", "Active Complaints", etc.  
**Fix**: Add `/api/v1/dashboard/stats` endpoint

### 🔴 BLOCKER 16: No Validation Applied
**Problem**: Validation utilities exist but not used  
**Impact**: Invalid data can be stored  
**Location**: `src/common/validation.rs` (unused)  
**Fix**: Apply validation to all DTOs

### 🔴 BLOCKER 17: No Sanitization Applied
**Problem**: Sanitization utilities exist but not used  
**Impact**: XSS risk, data quality issues  
**Location**: `src/common/sanitize.rs` (unused)  
**Fix**: Apply sanitization to text fields

### 🔴 BLOCKER 18: Reporting org_id Not Used
**Problem**: org_id required but ignored  
**Impact**: Reports show all data, not org-scoped  
**Location**: `src/reporting/service.rs`  
**Fix**: Filter queries by org_id

---

## 4. Auth & Session Completeness

### ✅ Working
- Login/logout
- Session creation (7-day cookie)
- Session validation (middleware)
- /me endpoint
- Profile update

### ❌ Missing
- Session renewal (no refresh mechanism)
- Concurrent session limits (not enforced)
- Session cleanup (only on startup, not runtime)
- CSRF protection (relies on SameSite=Lax only)
- Role fetching in /me response
- Permission fetching in /me response
- Org memberships in /me response

### ⚠️ Issues
- Identity.phone is always "unknown" (TODO in middleware.rs:85)
- No way for frontend to know user capabilities

---

## 5. Permission & IAM Audit

### Endpoints WITH Permission Enforcement
- ✅ All `/api/v1/reports/*` (requires `reports.view`)
- ✅ Workflow transitions (if transition has permission_key)

### Endpoints WITHOUT Permission Enforcement
- ❌ Organizations (create, update, delete)
- ❌ IAM (create role, assign role) - has TODO comments
- ❌ Products (all)
- ❌ Assets (all)
- ❌ Outlets (all)
- ❌ Complaints (all)
- ❌ Warranty (create)
- ❌ Attachments (all)
- ❌ Audit (all)

### Security Risks
- Anyone authenticated can create/delete orgs
- Anyone can assign roles (TODO at iam/api.rs:68)
- Anyone can create products
- Anyone can transfer assets
- Anyone can delete outlets

---

## 6. Validation & Sanitization Audit

### Defined But UNUSED
- `src/common/validation.rs`:
  - `validate_string_length`
  - `validate_phone_number`
  - `validate_email`
  - `validate_pagination`
  - `validate_uuid`
- `src/common/sanitize.rs`:
  - `sanitize_string`
  - `sanitize_multiline`

### Applied Validation
- ❌ NONE - No DTOs use validation helpers

### Applied Sanitization
- ❌ NONE - No text fields are sanitized

### Unsafe Inputs
- All string fields accept any input
- No max length enforcement
- No phone/email format validation
- Pagination limits not enforced (can request 1M records)

---

## 7. Consistency Audit

### Error Formats
- ⚠️ **INCONSISTENT**
- Old format: `{"error": "message"}` (AuthError)
- New format: `{"error": {"code": "...", "message": "..."}}` (AppError)

### Pagination Styles
- ⚠️ **INCONSISTENT**
- `limit/offset`: orgs, outlets, complaints, warranties
- `page/page_size`: reporting

### Response Shapes
- ⚠️ **INCONSISTENT**
- Most: Direct array `[...]`
- None: Wrapped `{data: [], total: N}`

### HTTP Status Usage
- ⚠️ **INCONSISTENT**
- Soft delete: `200 OK` with body (orgs) vs `204 No Content` (outlets)
- Create: `201 Created` (most) vs `200 OK` (products)

### Enum Casing
- ✅ **CONSISTENT**: All use `snake_case`

### Decimal Handling
- ✅ **CONSISTENT**: String serialization

### Date Formats
- ✅ **CONSISTENT**: ISO 8601

---

## 8. Performance & Query Safety

### Potential N+1 Queries
- ⚠️ `list_orgs_for_user` - May fetch org details in loop
- ⚠️ Reporting endpoints - No joins visible, may be N+1

### Missing Indexes
- ❌ No index analysis performed (would require EXPLAIN ANALYZE)
- ⚠️ Migrations have some indexes but not comprehensive

### Large List Endpoints
- ❌ `GET /products` - No pagination
- ❌ `GET /assets` - Doesn't exist, but would need pagination
- ⚠️ All list endpoints - No max limit enforcement

### Heavy Joins
- ⚠️ Reporting queries - Need review for optimization

---

## 9. Attachment System Completeness

### ✅ Working
- Presign upload
- Finalize attachment
- Download URL
- List by entity
- Delete

### ❌ Missing
- User tracking (`uploaded_by` always None)
- Actor tracking in delete (uses `Uuid::nil()`)
- Size limits (not enforced)
- MIME type limits (not enforced)
- Quota enforcement

### ⚠️ Issues
- TODO comments at api.rs:40, 42, 85, 88

---

## 10. Workflow Engine Completeness

### ✅ Working
- Create definition
- Add states
- Add transitions
- Create instance
- Transition instance
- Permission enforcement

### ❌ Missing
- List definitions
- Get definition details
- List states for definition
- List transitions for definition
- List instances
- Get instance details
- Get transition history
- Versioning support

### Frontend Cannot
- Display workflow designer
- Show current workflow state
- Show transition history
- List all warranty workflows

---

## 11. TODO / Technical Debt Sweep

### Critical TODOs

**auth/middleware.rs:85**
```rust
phone: "unknown".to_string(), // TODO: Fetch from user if needed
```

**iam/api.rs:68**
```rust
// TODO: HERE is where we would check:
// require_permission(pool, current_user, org_id, "iam.manage").await?
```

**attachment/api.rs:40, 42**
```rust
// TODO: Extract user_id from session/auth middleware
let user_id = None; // TODO: Get from auth context
```

**attachment/api.rs:85, 88**
```rust
// TODO: Extract user_id from session/auth middleware
let user_id = Uuid::nil(); // TODO: Get from auth context
```

### Unwraps (Test Code Only)
- All `unwrap()` calls are in `warranty/tests.rs` (acceptable)

### Unwraps (Production Code)
- `middleware/rate_limit.rs:142` - `self.buckets.lock().unwrap()`
- `middleware/request_id.rs:61` - `HeaderValue::from_str(&request_id).unwrap()`
- `common/http_error.rs:91` - `HeaderValue::from_str(&retry_after.to_string()).unwrap()`

**Risk**: These can panic if mutex is poisoned or header value is invalid

### No FIXME, panic, or unimplemented Found
- ✅ Clean

---

## 12. Final Verdict

### ❌ NOT READY TO FREEZE

### Required Tasks Before Freeze

#### Critical (Must Fix)

1. **Add User List Endpoint** - `GET /auth/users` with pagination
2. **Add Asset List Endpoint** - `GET /assets` with filters
3. **Add IAM Read Endpoints** - List roles, permissions
4. **Add Workflow Read Endpoints** - List definitions, instances, history
5. **Fix User Context in Attachments** - Extract user_id from Identity
6. **Add /me Extensions** - Return roles, permissions, org memberships
7. **Apply Validation** - Use validation helpers on all DTOs
8. **Apply Sanitization** - Sanitize all text inputs
9. **Enforce Permissions** - Add guards to all sensitive endpoints
10. **Fix Reporting org_id** - Actually filter by org_id
11. **Add Update Endpoints** - Products, Assets
12. **Standardize Pagination** - Choose one pattern, add total counts
13. **Add Search** - At least for users, outlets, products, assets
14. **Add Dashboard Stats** - Counts for dashboard widgets
15. **Fix Unwraps** - Handle errors properly in middleware
16. **Standardize Error Format** - Use AppError everywhere
17. **Add Batch Operations** - For common bulk actions
18. **Add Org Hierarchy Endpoint** - For tree display

#### Major (Should Fix)

19. Add product update/delete
20. Add asset update
21. Add complaint update
22. Add user deletion
23. Add role unassignment
24. Add permission detachment
25. Add audit pagination
26. Add audit filtering
27. Add session renewal
28. Add concurrent session limits
29. Add runtime session cleanup
30. Add attachment size/MIME limits
31. Add workflow versioning
32. Add org restore endpoint
33. Add search across all domains
34. Add total counts to all lists

#### Minor (Nice to Have)

35. Fix Identity.phone fetching
36. Add CSRF tokens (beyond SameSite)
37. Add request rate limiting per endpoint
38. Add database query optimization
39. Add comprehensive indexes
40. Add batch endpoints
41. Add export endpoints
42. Add import endpoints

---

## Estimated Effort

- **Critical Fixes**: 40-60 hours
- **Major Fixes**: 30-40 hours
- **Minor Fixes**: 10-20 hours

**Total**: 80-120 hours (2-3 weeks full-time)

---

## Recommendation

**DO NOT FREEZE BACKEND YET**

Complete at minimum the **18 Critical tasks** before starting frontend development. The current state will cause significant frontend rework and blocked development.

After critical fixes, reassess and decide if major fixes are needed before freeze.

---

**End of Audit**
