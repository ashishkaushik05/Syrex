# Syrex Backend Freeze Roadmap

**Goal**: Make backend production-ready and freeze API for frontend development  
**Timeline**: 5 phases, ~2-3 weeks  
**Based on**: Backend Readiness Audit (2026-02-02)

---

## Phase 21: Core CRUD Completion (Priority 1)
**Duration**: 3-4 days  
**Goal**: Add missing read/list/update endpoints that block basic frontend functionality

### Tasks

#### User Management
- [x] Add `GET /auth/users` - List all users with pagination (limit/offset)
- [x] Add `GET /auth/users?search={query}` - Search by name/phone
- [x] Add `GET /auth/users/{id}` - Get user by ID
- [x] Add `PATCH /auth/users/{id}` - Admin update user (name, email, status)
- [x] Add `DELETE /auth/users/{id}` - Soft delete user

#### Asset Management
- [x] Add `GET /assets` - List all assets with pagination
- [x] Add `GET /assets?outlet_id={id}` - Filter by outlet
- [x] Add `GET /assets?product_id={id}` - Filter by product
- [x] Add `GET /assets?status={status}` - Filter by status
- [x] Add `GET /assets?search={serial}` - Search by serial prefix
- [x] Add `PATCH /assets/{id}` - Update asset details

#### Product Management
- [x] Add `PATCH /products/{id}` - Update product
- [x] Add `DELETE /products/{id}` - Soft delete product
- [x] Add `GET /products?category={cat}` - Filter by category
- [x] Add `GET /products?search={query}` - Search by name

#### IAM Management
- [x] Add `GET /iam/roles` - List all roles
- [x] Add `GET /iam/roles/{id}` - Get role details
- [x] Add `GET /iam/roles/{id}/permissions` - List role permissions
- [x] Add `GET /iam/permissions` - List all permissions
- [x] Add `GET /iam/permissions/{id}` - Get permission details
- [x] Add `POST /iam/permissions` - Create permission (expose existing service)
- [x] Add `POST /iam/roles/{id}/permissions` - Attach permission to role
- [x] Add `DELETE /iam/roles/{id}/permissions/{perm_id}` - Detach permission
- [x] Add `DELETE /orgs/{org_id}/users/{user_id}/roles/{role_id}` - Unassign role

#### Workflow Visibility
- [x] Add `GET /workflow/definitions` - List all definitions
- [x] Add `GET /workflow/definitions/{id}` - Get definition details
- [x] Add `GET /workflow/definitions/{id}/states` - List states
- [x] Add `GET /workflow/definitions/{id}/transitions` - List transitions
- [x] Add `GET /workflow/instances` - List instances with filters
- [x] Add `GET /workflow/instances/{id}` - Get instance details
- [x] Add `GET /workflow/instances/{id}/history` - Get transition history

#### Organization Enhancements
- [x] Add `POST /orgs/{id}/restore` - Restore soft-deleted org
- [x] Add `GET /orgs/{id}/hierarchy` - Get full org tree
- [x] Add `GET /orgs?search={query}` - Search by name

#### Minor Additions
- [x] Add `PATCH /complaints/{id}` - Update complaint details
- [x] Add `GET /warranties?outlet_id={id}` - Filter warranties
- [x] Add `GET /warranties?asset_id={id}` - Filter warranties
- [x] Add pagination to audit endpoints

**Verification**:
- All CRUD operations complete for each domain
- All list endpoints have pagination
- Basic search works for users, products, assets, outlets

---

## Phase 22: User Context & Security (Priority 1)
**Duration**: 2-3 days  
**Goal**: Fix authentication context and enforce permissions consistently

### Tasks

#### Fix User Context Extraction
- [x] Fix `auth/middleware.rs:85` - Fetch actual phone from database
- [x] Fix `attachment/api.rs:40,42` - Extract user_id from Identity
- [x] Fix `attachment/api.rs:85,88` - Extract user_id from Identity (not Uuid::nil())
- [x] Update `auth/repo.rs` to JOIN users table in `get_session`
- [x] Update `auth/service.rs` to return `(Session, User)` tuple
- [x] Test user_id propagation in all endpoints

#### Extend /me Endpoint
- [x] Update `GET /auth/me` to return aggregated user context:
  - [x] User profile (flattened in response)
  - [x] Organizations with roles and permissions per org
  - [x] Created `AuthMeResponse` and `UserOrgSummary` models
  - [x] Implemented `get_full_profile` service function
  - [x] Single endpoint replaces multiple separate requests

#### Permission Enforcement
- [x] Create `PermissionGuard` middleware foundation in `middleware/permission.rs`
- [x] Implement full middleware with Transform and Service traits
- [x] **Type Safety**: Migrated to `PermissionKey` enum (27 variants)
- [x] **Performance**: Wrapped `Identity` in `Arc<T>` for efficient cloning
- [x] **Caching**: Batch query for all permissions (O(1) HashSet lookups)
- [x] Apply permission guards to:
  - [x] Organizations (using `OrgView`, `OrgManage`)
  - [x] IAM (using `IamView`, `IamManage`)
  - [ ] Products (require `CatalogRead`, `CatalogWrite`, `CatalogDelete`)
  - [ ] Assets (require `AssetsRead`, `AssetsWrite`, `AssetsDelete`)
  - [ ] Outlets (require `OutletRead`, `OutletWrite`, `OutletDelete`)
  - [ ] Complaints (require `ComplaintRead`, `ComplaintWrite`, `ComplaintDelete`)
  - [ ] Warranty (require `WarrantyRead`, `WarrantyWrite`)
  - [ ] Attachments (require `AttachmentRead`, `AttachmentWrite`, `AttachmentDelete`)
  - [ ] Audit (require `AuditView`)
  - [ ] Reporting (require `ReportsView`, `ReportsExport`)
  - [ ] Workflow (entity-specific permissions)
- [x] Document required permissions in API spec (see `docs/AUTH_SYSTEM.md`, `docs/MIDDLEWARE_GUIDE.md`)
- [ ] Seed default permissions in migration

#### Session Improvements
- [ ] Add session renewal endpoint `POST /auth/refresh`
- [ ] Add concurrent session limit (max 5 per user)
- [x] Add runtime session cleanup (runs on startup, needs cron job)
- [ ] Add `GET /auth/sessions` - List user's active sessions
- [ ] Add `DELETE /auth/sessions/{id}` - Revoke specific session

**Verification**:
- ✅ User context correctly tracked in all operations
- ✅ /me returns complete user capabilities (aggregated response)
- ✅ Permission checks prevent unauthorized access (type-safe with PermissionKey)
- ✅ Session management works correctly (cleanup on startup)
- ⚠️ Remaining: Apply guards to 9 more modules, session improvements

**Documentation Created**:
- ✅ `docs/AUTH_SYSTEM.md` - Architecture, middleware ordering, session management, permission caching
- ✅ `docs/MIDDLEWARE_GUIDE.md` - All 8 middleware types, ordering requirements, patterns
- ✅ `docs/PHASE22_PERMISSION_GUARDS_STATUS.md` - Implementation status and remaining work

---

## Phase 23: Validation & Sanitization (Priority 1)
**Duration**: 2 days  
**Goal**: Apply validation and sanitization to all inputs

### Tasks

#### Apply Validation
- [ ] Create validation macro or trait for DTOs
- [ ] Apply to all DTOs:
  - [ ] Auth: phone (10-15 digits), password (min 8 chars)
  - [ ] Organizations: name (1-255 chars)
  - [ ] Outlets: phone, email, GST, PAN formats
  - [ ] Products: name, prices (positive), percentages (0-100)
  - [ ] Assets: serial number format
  - [ ] Complaints: customer phone, description (max length)
  - [ ] Warranty: dates (purchase < expiry)
  - [ ] Attachments: file size (max 10MB), MIME types (whitelist)
- [ ] Enforce pagination limits (max 100 per page)
- [ ] Add UUID validation to path params

#### Apply Sanitization
- [ ] Sanitize all text inputs before storage:
  - [ ] User names, emails
  - [ ] Organization names
  - [ ] Outlet names, addresses
  - [ ] Product names, descriptions
  - [ ] Complaint descriptions
  - [ ] Warranty notes
- [ ] Trim whitespace
- [ ] Collapse multiple spaces
- [ ] Remove control characters
- [ ] Normalize unicode

#### Error Handling
- [ ] Return validation errors with field names
- [ ] Use consistent error format: `{error: {code, message, fields: [{field, error}]}}`
- [ ] Add field-level error messages

**Verification**:
- Invalid inputs rejected with clear error messages
- All text fields sanitized
- Pagination limits enforced
- No XSS vulnerabilities

---

## Phase 24: Consistency & Standards (Priority 2)
**Duration**: 2 days  
**Goal**: Standardize API patterns for consistent frontend integration

### Tasks

#### Standardize Pagination
- [ ] Choose standard: `limit/offset` with `total` count
- [ ] Update all list endpoints to return:
  ```json
  {
    "data": [...],
    "pagination": {
      "limit": 20,
      "offset": 0,
      "total": 150
    }
  }
  ```
- [ ] Update reporting endpoints to match
- [ ] Document pagination in API spec

#### Standardize Error Format
- [ ] Migrate all errors to AppError format
- [ ] Remove old AuthError format
- [ ] Ensure all errors return:
  ```json
  {
    "error": {
      "code": "validation_error",
      "message": "Input validation failed",
      "fields": [
        {"field": "phone", "error": "Invalid phone number"}
      ]
    }
  }
  ```

#### Standardize Response Status
- [ ] All creates: `201 Created`
- [ ] All soft deletes: `200 OK` with deleted entity
- [ ] All hard deletes: `204 No Content`
- [ ] All updates: `200 OK`
- [ ] All reads: `200 OK` or `404 Not Found`

#### Fix Reporting org_id
- [ ] Update all reporting service functions to filter by org_id
- [ ] Add org_id validation (user must belong to org)
- [ ] Test org scoping works correctly

#### Add Search Consistency
- [ ] All search uses `?search={query}` param
- [ ] Search is case-insensitive
- [ ] Search uses ILIKE with % wildcards
- [ ] Document searchable fields per endpoint

**Verification**:
- All endpoints follow same patterns
- Frontend can use consistent logic
- No special cases or exceptions

---

## Phase 25: Dashboard & Analytics (Priority 2)
**Duration**: 2 days  
**Goal**: Add endpoints for dashboard widgets and analytics

### Tasks

#### Dashboard Stats Endpoint
- [ ] Create `GET /api/v1/dashboard/stats?org_id={id}`
- [ ] Return:
  ```json
  {
    "users": {"total": 150, "active": 120, "inactive": 30},
    "organizations": {"total": 45, "active": 40},
    "outlets": {"total": 200, "active": 180},
    "products": {"total": 50},
    "assets": {
      "total": 10000,
      "by_status": {
        "manufactured": 1000,
        "in_stock": 5000,
        "sold": 3500,
        "under_service": 500
      }
    },
    "complaints": {
      "total": 500,
      "open": 50,
      "assigned": 100,
      "resolved": 300,
      "closed": 50
    },
    "warranties": {
      "total": 800,
      "active": 600,
      "claimed": 150,
      "expired": 50
    }
  }
  ```

#### Batch Operations
- [ ] Add `POST /api/v1/assets/batch/transfer` - Bulk transfer
- [ ] Add `POST /api/v1/users/batch/assign` - Bulk assign to org
- [ ] Add `PATCH /api/v1/outlets/batch/update` - Bulk update
- [ ] Add `DELETE /api/v1/assets/batch/delete` - Bulk delete

#### Analytics Endpoints
- [ ] Add `GET /api/v1/analytics/sales-trend?org_id={id}&period={month}`
- [ ] Add `GET /api/v1/analytics/complaint-trend?org_id={id}&period={month}`
- [ ] Add `GET /api/v1/analytics/warranty-trend?org_id={id}&period={month}`
- [ ] Add `GET /api/v1/analytics/top-products?org_id={id}&limit=10`
- [ ] Add `GET /api/v1/analytics/top-outlets?org_id={id}&limit=10`

#### Export Endpoints
- [ ] Add `GET /api/v1/export/assets?org_id={id}&format=csv`
- [ ] Add `GET /api/v1/export/complaints?org_id={id}&format=csv`
- [ ] Add `GET /api/v1/export/warranties?org_id={id}&format=csv`
- [ ] Add `GET /api/v1/export/audit?org_id={id}&format=csv`

**Verification**:
- Dashboard loads with real-time stats
- Batch operations work efficiently
- Analytics provide useful insights
- Export generates valid CSV files

---

## Phase 26: Production Hardening (Priority 1)
**Duration**: 2-3 days  
**Goal**: Fix production risks and ensure stability

### Tasks

#### Fix Unwraps
- [ ] Fix `middleware/rate_limit.rs:142` - Handle poisoned mutex
- [ ] Fix `middleware/request_id.rs:61` - Handle invalid header values
- [ ] Fix `common/http_error.rs:91` - Handle header conversion errors
- [ ] Add error logging for all failure cases

#### Database Optimization
- [ ] Add indexes:
  - [ ] `users(phone)` - Login queries
  - [ ] `sessions(user_id, expires_at)` - Session validation
  - [ ] `assets(serial_number)` - Asset lookup
  - [ ] `assets(current_outlet_id)` - Outlet filtering
  - [ ] `complaints(asset_id, status)` - Complaint filtering
  - [ ] `warranties(asset_id, outlet_id)` - Warranty filtering
  - [ ] `audit_logs(entity_type, entity_id)` - Audit queries
  - [ ] `workflow_instances(entity_type, entity_id)` - Workflow queries
- [ ] Add composite indexes for common queries
- [ ] Run EXPLAIN ANALYZE on all list endpoints

#### Rate Limiting Enhancements
- [ ] Add per-endpoint rate limits (stricter for writes)
- [ ] Add IP whitelist for internal services
- [ ] Add rate limit bypass for admin users
- [ ] Log rate limit violations

#### Attachment Limits
- [ ] Enforce max file size (10MB default, configurable)
- [ ] Enforce MIME type whitelist (images, PDFs, documents)
- [ ] Add virus scanning hook (placeholder for future)
- [ ] Add storage quota per org

#### Error Logging
- [ ] Add structured logging for all errors
- [ ] Log request context (user_id, org_id, request_id)
- [ ] Add error aggregation (count by type)
- [ ] Add alerting for critical errors

#### Health Checks
- [ ] Enhance `/health` to check:
  - [ ] Database connectivity
  - [ ] MinIO connectivity
  - [ ] Session store health
  - [ ] Rate limiter health
- [ ] Add `/health/ready` for readiness probe
- [ ] Add `/health/live` for liveness probe

**Verification**:
- No unwraps in production code
- All queries use indexes
- Rate limiting works correctly
- Attachment limits enforced
- Health checks accurate

---

## Phase 27: Documentation & Testing (Priority 2)
**Duration**: 2 days  
**Goal**: Document API and add integration tests

### Tasks

#### Update API Documentation
- [ ] Update `FRONTEND_INTEGRATION_SPEC.md` with all new endpoints
- [ ] Document all permission requirements
- [ ] Document all validation rules
- [ ] Document all error codes
- [ ] Add request/response examples for all endpoints
- [ ] Document rate limits per endpoint

#### Integration Tests
- [ ] Add tests for auth flow (register, login, logout, refresh)
- [ ] Add tests for user CRUD
- [ ] Add tests for org CRUD and hierarchy
- [ ] Add tests for IAM (roles, permissions, assignments)
- [ ] Add tests for product/asset CRUD
- [ ] Add tests for outlet CRUD
- [ ] Add tests for complaint lifecycle
- [ ] Add tests for workflow transitions
- [ ] Add tests for warranty lifecycle
- [ ] Add tests for attachment upload/download
- [ ] Add tests for reporting endpoints
- [ ] Add tests for permission enforcement
- [ ] Add tests for validation/sanitization

#### Load Testing
- [ ] Test list endpoints with 10k+ records
- [ ] Test concurrent requests (100+ users)
- [ ] Test rate limiting under load
- [ ] Test database connection pool
- [ ] Identify and fix bottlenecks

#### Migration Testing
- [ ] Test migrations on fresh database
- [ ] Test migrations with existing data
- [ ] Test rollback scenarios
- [ ] Document migration order

**Verification**:
- API documentation complete and accurate
- All critical paths have integration tests
- System handles expected load
- Migrations work reliably

---

## Success Criteria

### Phase 21 Complete When:
- ✅ All domains have complete CRUD operations
- ✅ All list endpoints have pagination and search
- ✅ Workflow is fully visible via API
- ✅ Phase 21 Marked Complete (2026-02-02)

### Phase 22 Complete When:
- ✅ User context tracked in all operations
- ✅ /me returns complete user capabilities
- ⚠️ All endpoints enforce permissions (2/11 modules done: Orgs, IAM)
- ⚠️ Session management is robust (cleanup works, needs refresh endpoint)
- ✅ Type-safe permission system implemented
- ✅ Comprehensive documentation created

### Phase 23 Complete When:
- ✅ All inputs validated
- ✅ All text sanitized
- ✅ Validation errors are clear and actionable

### Phase 24 Complete When:
- ✅ All endpoints follow same patterns
- ✅ Pagination is consistent
- ✅ Error format is standardized
- ✅ org_id scoping works everywhere

### Phase 25 Complete When:
- ✅ Dashboard stats endpoint works
- ✅ Batch operations available
- ✅ Analytics provide insights
- ✅ Export works for all domains

### Phase 26 Complete When:
- ✅ No unwraps in production code
- ✅ All queries optimized with indexes
- ✅ Rate limiting production-ready
- ✅ Health checks comprehensive

### Phase 27 Complete When:
- ✅ API documentation complete
- ✅ Integration tests cover critical paths
- ✅ Load testing passed
- ✅ Migrations tested

---

## Backend Freeze Checklist

Before declaring backend frozen:

### API Completeness
- [x] All CRUD operations exist for all domains
- [x] All list endpoints have pagination
- [x] All list endpoints have search/filter
- [x] All endpoints return total counts
- [ ] Batch operations available for common tasks

### Security
- [ ] All endpoints enforce authentication
- [ ] All endpoints enforce permissions
- [ ] All inputs validated
- [ ] All text sanitized
- [ ] Rate limiting configured
- [ ] Session management secure

### Consistency
- [ ] Pagination standardized
- [ ] Error format standardized
- [ ] Response status codes consistent
- [ ] Naming conventions consistent

### Performance
- [ ] All queries use indexes
- [ ] No N+1 queries
- [ ] Connection pooling configured
- [ ] Rate limiting prevents abuse

### Observability
- [ ] Structured logging implemented
- [ ] Health checks comprehensive
- [ ] Error tracking configured
- [ ] Audit logging complete

### Documentation
- [ ] API spec complete and accurate
- [ ] All endpoints documented
- [ ] All permissions documented
- [ ] All validation rules documented

### Testing
- [ ] Integration tests for all domains
- [ ] Permission tests
- [ ] Validation tests
- [ ] Load tests passed

### Production Readiness
- [ ] No TODOs in production code
- [ ] No unwraps in production code
- [ ] No hardcoded values
- [ ] Configuration via environment variables
- [ ] Migrations tested

---

## Timeline Summary

| Phase | Duration | Priority | Dependencies |
|-------|----------|----------|--------------|
| 21: Core CRUD | 3-4 days | P1 | None |
| 22: Security | 2-3 days | P1 | Phase 21 |
| 23: Validation | 2 days | P1 | Phase 21 |
| 24: Consistency | 2 days | P2 | Phase 21, 22, 23 |
| 25: Dashboard | 2 days | P2 | Phase 21 |
| 26: Hardening | 2-3 days | P1 | Phase 21, 22, 23 |
| 27: Documentation | 2 days | P2 | All phases |

**Total**: 15-18 days (3-3.5 weeks)

---

## Execution Strategy

### Week 1: Foundation
- **Days 1-4**: Phase 21 (Core CRUD)
- **Days 5-7**: Phase 22 (Security) + Phase 23 (Validation) in parallel

### Week 2: Polish
- **Days 8-9**: Phase 24 (Consistency)
- **Days 10-11**: Phase 25 (Dashboard)
- **Days 12-14**: Phase 26 (Hardening)

### Week 3: Finalize
- **Days 15-16**: Phase 27 (Documentation)
- **Days 17-18**: Final testing and freeze

---

## Post-Freeze Policy

Once backend is frozen:

### Allowed Changes
- ✅ Bug fixes (with regression tests)
- ✅ Performance optimizations (with benchmarks)
- ✅ Security patches
- ✅ Documentation updates

### Prohibited Changes
- ❌ New endpoints
- ❌ Breaking changes to existing endpoints
- ❌ Schema changes
- ❌ New features

### Change Process
1. Document change in GitHub issue
2. Get approval from tech lead
3. Add regression tests
4. Update API documentation
5. Notify frontend team
6. Deploy with version tag

---

**End of Roadmap**
