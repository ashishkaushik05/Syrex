# Syrex Audit Report — Changes Since Last Commit

**Date:** 2026-02-15
**Scope:** All modified/new files since last git commit (`HEAD`)

---

## Executive Summary

A substantial set of changes was made across both backend and frontend. The backend saw major auth/org/middleware refactors (scoped permissions, org hierarchy, manager/status fields). The frontend progressed through Phase 10 (Complaints), added new SDK functions, and implemented comprehensive page coverage. Several bugs and misalignments were discovered.

| Area | Files Changed | New Files | Bugs Found | Misalignments |
|------|:---:|:---:|:---:|:---:|
| Backend | ~25 | 3 | 2 | 0 |
| Frontend | ~50+ | 30+ | 2 | 5 |
| Docs | 1 | 0 | 0 | 1 stale |
| Seed | 1 | 0 | 0 | 0 |

---

## 🐛 Bugs Found

### Bug 1: Duplicate `reporting::api::configure` in Backend

**File:** [mod.rs](file:///home/ashish/Documents/code/Syrex/backend/src/api/mod.rs)
**Lines:** 68–69

```rust
.configure(crate::reporting::api::configure)
.configure(crate::reporting::api::configure)  // DUPLICATE
```

**Impact:** Registers all reporting routes twice. May cause route conflicts or double-execution.
**Fix:** Remove the duplicate line.
**Severity:** 🟡 Medium

---

### Bug 2: Duplicate Route Spreads in Frontend Router

**File:** [router.tsx](file:///home/ashish/Documents/code/Syrex/frontend/src/app/router.tsx#L78-L84)

```tsx
...catalogRoutes,
...inventoryRoutes,
...outletRoutes,
...catalogRoutes,      // DUPLICATE
...inventoryRoutes,    // DUPLICATE
...outletRoutes,       // DUPLICATE
...complaintRoutes,
...settingsRoutes,
```

**Impact:** catalog, inventory, and outlet routes are registered twice. May cause React Router ambiguity.
**Fix:** Remove lines 81–83 (the second set).
**Severity:** 🟡 Medium

---

### Bug 3: Dead Orphan File — [complaint-details-page.tsx](file:///home/ashish/Documents/code/Syrex/frontend/src/pages/complaints/complaint-details-page.tsx)

**File:** [complaint-details-page.tsx](file:///home/ashish/Documents/code/Syrex/frontend/src/pages/complaints/complaint-details-page.tsx) (173 lines)

Not imported anywhere. The active file is [complaint-detail-page.tsx](file:///home/ashish/Documents/code/Syrex/frontend/src/pages/complaints/complaint-detail-page.tsx) (188 lines, used in `complaints.routes.tsx`).

**Fix:** Delete [complaint-details-page.tsx](file:///home/ashish/Documents/code/Syrex/frontend/src/pages/complaints/complaint-details-page.tsx).
**Severity:** 🟢 Low

---

## ⚠️ Type Misalignments (Frontend ↔ Backend)

### 1. [Organization](file:///home/ashish/Documents/code/Syrex/frontend/src/api/types.ts#275-284) missing `manager_id` and `status`

**Backend** ([models.rs](file:///home/ashish/Documents/code/Syrex/backend/src/org/models.rs)):
```rust
pub manager_id: Option<UserId>,
pub status: OrganizationStatus,
```

**Frontend** ([types.ts:L275-283](file:///home/ashish/Documents/code/Syrex/frontend/src/api/types.ts#L275-L283)):
```ts
export interface Organization {
  // Missing: manager_id, status
}
```

### 2. [CreateOrgRequest](file:///home/ashish/Documents/code/Syrex/backend/src/org/models.rs#27-41) missing `manager_id` and `status`

Backend has `manager_id: Option<UserId>` and `status: OrganizationStatus` (defaults to `onboarding`).
Frontend only sends [name](file:///home/ashish/Documents/code/Syrex/backend/src/iam/repo.rs#252-269), `type`, `parent_id`.

### 3. [UpdateOrgRequest](file:///home/ashish/Documents/code/Syrex/backend/src/org/models.rs#44-51) missing `manager_id` and `status`

Same pattern — backend accepts `manager_id` and `status` but frontend DTOs don't include them.

### 4. [ListOrgsFilters](file:///home/ashish/Documents/code/Syrex/backend/src/org/models.rs#61-69) missing `status`

Backend supports filtering by `status: Option<OrganizationStatus>`. Frontend filter does not include it.

### 5. [Identity](file:///home/ashish/Documents/code/Syrex/frontend/src/api/types.ts#258-264) interface — [AuthMeResponse](file:///home/ashish/Documents/code/Syrex/frontend/src/api/types.ts#594-598) field name change

Backend changed [orgs](file:///home/ashish/Documents/code/Syrex/backend/src/org/repo.rs#73-177) to `organizations` in [AuthMeResponse](file:///home/ashish/Documents/code/Syrex/frontend/src/api/types.ts#594-598). Need to verify the frontend [Identity](file:///home/ashish/Documents/code/Syrex/frontend/src/api/types.ts#258-264) type (`orgs: UUID[]`) still maps correctly through the API.

> [!WARNING]
> These type misalignments mean the frontend **cannot** display or edit org managers/status even though the backend fully supports it. This blocks org management features from being complete.

---

## Backend Changes — Detailed Analysis

### Authentication (`backend/src/auth/`)

| Change | Description |
|--------|-------------|
| Login handler | Now accepts both email and phone login. First tries phone, then email. |
| `AuthMeResponse` | New structure with `user`, `organizations` (was `orgs`), `roles`, `permissions`, `current_org` |
| Identity model | Added `OrgPermission` struct for org-scoped permissions. `identity.orgs` now carries org IDs. `has_permission()` checks both scoped and global. |
| User queries | `get_user_by_email()` added, `get_org_ancestry()` added for hierarchy traversal. |
| Session | Session cleanup, better error handling. |

### Middleware (`backend/src/middleware/`)

| Change | Description |
|--------|-------------|
| `PermissionGuard` | **Rewritten.** Now extracts `org_id` from path params / query params / `X-Org-Id` header. Does **scoped** permission check against org context, **then falls back to global** check. |
| `OrgContextMiddleware` | Enhanced org context extraction from JWT/session. |
| `RateLimiter` | Adjusted: admin users bypass rate limiting. |

### Organizations (`backend/src/org/`)

| Change | Description |
|--------|-------------|
| `Organization` model | Added `manager_id: Option<UserId>`, `status: OrganizationStatus` |
| `CreateOrgRequest` | Added `manager_id`, `status` (default: `onboarding`) |
| `UpdateOrgRequest` | Added `manager_id`, `status` |
| `ListOrgsFilters` | Added `status` filter |
| `OrgHierarchyNode` | New model: flattens `Organization` + optional `UserProfile` manager |
| `create_org` API | Permission check moved into handler (not middleware). Bootstrap: allows first root org if user has no orgs. Child orgs require `org:manage` on parent. Auto-assigns creator as Admin role. |
| `update_org` service | Validates `manager_id` exists as user; validates `status` transition to `active` requires a manager |
| `list_orgs` repo | Added `status` filter support |

### Inventory (`backend/src/inventory/`)

| Change | Description |
|--------|-------------|
| `CreateAssetRequest` | Added `current_outlet_id` |
| `BatchCreateAssetRequest` | Added `current_outlet_id` |
| `LedgerEntry` | Updated to carry outlet context |
| Repo/Service | Asset creation now supports outlet assignment at creation time |

### Outlets (`backend/src/outlet/`)

| Change | Description |
|--------|-------------|
| `check_outlet_name_exists()` | New repo function for create validation |
| `check_outlet_name_exists_exclude_id()` | New repo function for update validation |
| Service | Both `create_outlet` and `update_outlet` now validate name uniqueness within the same org |

### Core (`backend/src/lib.rs`)

| Change | Description |
|--------|-------------|
| CORS | Added `Cors::default()` with allowed origins for dev ports (5173, 5174, 5175) |
| API prefix | Auth routes moved to `/api/v1/auth` |

### Migrations

| File | Description |
|------|-------------|
| `20260215120000_fix_product_categories.sql` | Drops old constraint, fixes `tubular_battery` → `tall_tubular_battery`, re-adds constraint with all 8 valid categories |
| `20260215154000_add_org_manager_status.sql` | Creates `organization_status` enum (`active`, `inactive`, `onboarding`), adds `manager_id` (FK→users) and `status` columns, creates manager index |

---

## Frontend Changes — Detailed Analysis

### API Layer (`frontend/src/api/`)

| File | Status | Notes |
|------|--------|-------|
| `types.ts` | ✅ Extensive | 734 lines. All enums, DTOs, and interfaces. **Missing org manager/status fields.** |
| `sdk/auth.ts` | ✅ Complete | Login, logout, getMe, updateProfile |
| `sdk/catalog.ts` | ✅ Complete | Product CRUD |
| `sdk/complaints.ts` | ✅ Complete | List, get, create, update, assign, resolve, reject, close, createWarranty |
| `sdk/iam.ts` | ✅ Complete | Roles/permissions CRUD |
| `sdk/inventory.ts` | ✅ Complete | Asset CRUD, batch create, movement |
| `sdk/org.ts` | ✅ Complete | Org CRUD, hierarchy, user-org operations |
| `sdk/outlet.ts` | ✅ Complete | Outlet CRUD |

### Feature Modules (`frontend/src/features/`)

| Module | Files | Status |
|--------|-------|--------|
| Auth | `auth-store.ts`, `permissions.ts` | ✅ Complete — 12 permission groups, Zustand store |
| Catalog | `catalog-queries.ts`, `product-form.tsx` | ✅ Complete |
| Complaints | `complaint-queries.ts`, `complaint-form.tsx`, `assign-engineer-dialog.tsx`, `complaint-status-chip.tsx`, `types.ts` | ✅ Complete |
| IAM | `iam-queries.ts`, `role-form.tsx` | ✅ Complete |
| Inventory | `inventory-queries.ts`, `asset-list.tsx`, `asset-status-chip.tsx` | ✅ Complete |
| Org | `org-queries.ts`, `org-form.tsx` | ✅ Complete |
| Outlets | `outlet-queries.ts`, `outlet-form.tsx` | ✅ Complete |
| Users | `user-queries.ts`, `user-create-dialog.tsx`, `user-list.tsx` | ✅ Complete |

### Pages (`frontend/src/pages/`)

| Module | Pages | Status |
|--------|-------|--------|
| Auth | `login-page.tsx` | ✅ |
| Dashboard | `dashboard-page.tsx` | ✅ |
| Error | `forbidden.tsx`, `not-found.tsx` | ✅ |
| Hierarchy | `HierarchyPage.tsx` | ✅ |
| Org | `org-list-page.tsx`, `org-create-page.tsx`, `org-details-page.tsx` | ✅ |
| Catalog | `product-list-page.tsx`, `product-create-page.tsx`, `product-edit-page.tsx` | ✅ |
| Inventory | `inventory-list-page.tsx`, `asset-detail-page.tsx`, `batch-create-asset-page.tsx` | ✅ |
| Outlets | `outlet-list-page.tsx`, `outlet-create-page.tsx`, `outlet-details-page.tsx`, `outlet-edit-page.tsx` | ✅ |
| Complaints | `complaint-list-page.tsx`, `complaint-create-page.tsx`, `complaint-detail-page.tsx` | ✅ |
| Settings | `settings-layout.tsx`, `user-list-page.tsx`, `role-list-page.tsx`, `role-details-page.tsx` | ✅ |

### Routing & Navigation

- **Routes:** 7 modules (dashboard, auth, org, settings, catalog, inventory, outlets, complaints)
- **Sidebar:** 7 items (Dashboard, Organization, Catalog, Inventory, Outlets, History, Complaints)
- **Permissions:** All routes protected with `PermissionGuard` except Dashboard

---

## Seed File Analysis

**File:** [seed.rs](file:///home/ashish/Documents/code/Syrex/backend/src/bin/seed.rs) (537 lines)

| Entity | Count | Details |
|--------|:---:|---------|
| Users | 10 | 3 test users + 7 Syrex hierarchy users |
| Organizations | 7 | 3 test (flat) + 4 Syrex (hierarchical: Corp → 3 Regions) |
| Outlets | 3 | Linked to test orgs |
| Products | 2 | Tubular + Automotive battery |
| Assets | 2 | Both at Test Main Outlet |
| Roles | 3 | Admin, Manager, Staff (fetched from existing) |

**Observations:**
- ✅ Comprehensive cleanup section handles FK dependencies properly
- ✅ Syrex hierarchy correctly models Corp → Region parent-child
- ✅ Role assignments cover all combinations (Admin@Corp, Manager@Region, Staff@Region)
- ✅ All users use password `password123` (Argon2id hash)
- ⚠️ Test orgs are created without `manager_id` or `status` (defaults to `onboarding` via migration)

---

## Documentation Status

### `FRONTEND_ROADMAP.md` — **STALE**

Phase 10 (Complaints) is marked as `[ ]` (not done), but it is **fully implemented and verified**:
- ✅ Complaint List with filters + search
- ✅ Complaint Detail Page
- ✅ Create Complaint Form
- ✅ Assign Engineer UI
- ✅ State Transitions (Resolve, Reject, Close)

Phases 1–9 are correctly marked as `[x]`.

---

## Prioritized Action Items

### 🔴 High Priority
1. **Fix duplicate `reporting::api::configure`** in `backend/src/api/mod.rs` (line 69)
2. **Fix duplicate route spreads** in `frontend/src/app/router.tsx` (lines 81–83)
3. **Add `manager_id` and `status` to frontend `Organization` types** — blocks org management features

### 🟡 Medium Priority
4. **Add `OrganizationStatus` enum** to frontend `types.ts`
5. **Update `CreateOrgRequest` and `UpdateOrgRequest`** to include `manager_id` and `status`
6. **Update `ListOrgsFilters`** to include `status` filter
7. **Verify `Identity` type** maps correctly after `AuthMeResponse` field rename (`orgs` → `organizations`)

### 🟢 Low Priority
8. **Delete orphan file** `complaint-details-page.tsx`
9. **Update `FRONTEND_ROADMAP.md`** — mark Phase 10 as `[x]`
10. **Add `status` to seed test orgs** — currently relies on migration default (`onboarding`)
