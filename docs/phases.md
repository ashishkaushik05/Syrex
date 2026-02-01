# 📘 SYREX — Development Phases (Domain-First Architecture)

## Purpose

This document defines the **exact build order** for Syrex.

This is **not feature order**.
This is **dependency order**.

We always build:

Infrastructure → Domain → Security → Engine → Business Flows → UI

This prevents:

* rewrites
* schema churn
* broken invariants
* tech debt

---

## Core Rules

After **every phase**:

1. server compiles
2. tests pass
3. migrations run
4. minimal API works
5. manual Postman verification
6. commit + tag

Never continue with broken builds.

Never skip phases.

Correctness > speed.

---

---

# ✅ Phase 0 — Repo & Foundation

## Goal

Project structure only.

## Tasks

* monorepo layout
* backend folder
* Rust project init
* docs
* .agent skills
* config system

## Result

* server compiles
* empty server runs

---

---

# ✅ Phase 1 — Server Skeleton

## Goal

Minimal HTTP server.

## Tasks

* Actix Web setup
* `/health`
* config loader
* structured logging

## Result

* server boots
* health endpoint OK

---

---

# ✅ Phase 2 — Database Foundation

## Goal

Connectivity only.

## Tasks

* PostgreSQL
* SQLx
* pool
* migrations infra

## Result

* DB connects
* migrations run

---

---

# ✅ Phase 3 — Auth Core (Identity Only)

## Goal

Authentication only.

⚠️ No business logic allowed.

## Tasks

* users table
* Argon2 hashing
* login endpoint
* session creation
* cookie middleware

## Result

* login works
* session works

---

---

# ✅ Phase 4 — Users & Profiles

## Goal

User management.

## Tasks

* profile model
* CRUD
* admin creates users

## Result

* users manageable

---

---

# ✅ Phase 5 — Session Hardening

## Goal

Secure lifecycle.

## Tasks

* session rotation
* cleanup expired sessions
* HttpOnly cookies
* SameSite cookies
* DB indexes

## Result

* sessions secure
* no fixation
* cleanup safe

---

---

# 🟢 DOMAIN FOUNDATION STARTS HERE

From now on:

NO auth work
NO workflows
NO fancy systems

Only **pure business modeling**

---

---

# ✅ Phase 6 — Metadata Layer (Enums & Shared Types)

## Goal

Single source of truth for all enums and domain types.

## Tasks

* [x] Create `src/business/metadata.rs`
* [x] Define enums (ClaimStatus, RequestType, etc.)
* [x] Define newtypes (ProductId, AssetId, etc.)

> **Status**: ✅ Completed.
> Centralized metadata module created. All shared enums and newtypes defined.

## Result

All business constants centralized.

## Tests

* compile only

---

---

# ✅ Phase 7 — Product Catalog (SKUs)

## Goal

Define products only (templates, not physical units).

## Tasks

* [x] product model
* [x] warranty policy fields
* [x] pricing fields
* [x] dimensions
* [x] CRUD APIs

> **Status**: ✅ Completed.
> Product catalog implemented with PostgreSQL backend.

## Result

Products exist.

## Tests

* product CRUD

---

---

# ✅ Phase 8 — Asset System (Serialized Units)

## Goal

Track physical batteries.

## Tasks

* [x] asset model
* [x] serial key unique constraint
* [x] link → product
* [x] lifecycle status

> **Status**: ✅ Completed.
> Asset tracking implemented using serialized units.

## Result

Each battery tracked independently.

## Tests

* uniqueness invariant

---

---

# ✅ Phase 9 — Inventory Ledger

## Goal

Correct stock accounting.

Ledger only.
No counters.

## Tasks

* [x] inventory movement table
* [x] IN / OUT / RETURN / REPLACEMENT
* [x] ownership/location tracking
* [x] append-only ledger

> **Status**: ✅ Completed.
> Immutable ledger implemented for tracking all asset movements.

## Result

Inventory mathematically correct.

## Tests

* ownership invariants

---

---

# ✅ Phase 10 — Outlet / Distributor Management

**Status:** ✅ **COMPLETE**

## Goal

Introduce the Outlet/Distributor domain model to define "who owns stock" in the inventory system.

## Tasks

* [x] Create `outlets` table with comprehensive fields (identity, contact, address, business docs, banking, hierarchy)
* [x] Add constraints (GST uniqueness, parent FK) and indexes
* [x] Implement outlet module (errors, models, repo, service, API)
* [x] Create CRUD API endpoints (`POST`, `GET`, `PATCH`, `DELETE` at `/api/v1/outlets`)
* [x] Add soft delete functionality with `deleted_at` column
* [x] Implement pagination (limit/offset)
* [x] Add composite index for hierarchical queries
* [x] Verify all operations and constraints

> **Status**: ✅ Completed.
> Complete outlet management system with soft deletes, pagination, and production polish.

## Result

**Database**:
- `outlets` table with all required fields
- Unique GST constraint (for non-NULL values)
- Parent-child hierarchy support via `parent_id`
- Soft delete support with `deleted_at`
- Auto-update `updated_at` trigger
- Composite index: `(parent_id, created_at DESC) WHERE deleted_at IS NULL`

**Module**: Complete outlet module at `src/outlet/`
- Domain errors (`OutletError`)
- Models (`Outlet`, `CreateOutletRequest`, `UpdateOutletRequest`, `ListOutletsQuery`)
- Repository with SQLx compile-time queries
- Service layer with validation and soft delete logic
- API handlers with proper HTTP status codes

**Features**:
- ✅ CRUD operations (Create, Read, Update, Delete)
- ✅ Soft delete (preserves historical data)
- ✅ Restore deleted outlets
- ✅ Hard delete (admin only)
- ✅ Pagination with limit/offset
- ✅ Filter by `include_deleted` parameter
- ✅ GST uniqueness constraint enforced
- ✅ Parent-child hierarchy working

## Tests

* outlet CRUD
* soft delete and restore
* pagination

---

---

# ✅ Phase 11 — Customer Complaint System

**Status:** ✅ **COMPLETE**

## Goal

Customer issue intake and lifecycle management with deterministic state machine.

## Tasks

* [x] Extend metadata with `ComplaintId`, `ComplaintStatus`, `ComplaintRequestType`
* [x] Create `complaints` table migration
* [x] Implement complaint module (models, repo, service, errors, API)
* [x] Enforce deterministic state machine transitions
* [x] Add asset validation (no complaints on scrapped assets)
* [x] Register complaint routes at `/api/v1/complaints`
* [x] Extend `AuthError` with `Unauthorized` and `InvalidInput` variants

> **Status**: ✅ Completed.
> Production-ready complaint system with state machine enforcement and asset validation.

## Result

**Metadata** (`src/business/metadata.rs`):
- `ComplaintId`: Newtype wrapper for UUID-based identifiers
- `ComplaintStatus`: State machine enum (Open → Investigating → Assigned → Resolved → Closed)
- `ComplaintRequestType`: Categorization (Performance, Damage, Replacement, Other)

**Database**:
- `complaints` table with customer snapshot (denormalized)
- Asset reference (required, FK to assets)
- Outlet reference (optional, FK to outlets)
- Assignment tracking (ASI, engineer)
- Lifecycle status with timestamps
- Performance indexes: asset_id, outlet_id, status, created_at, assigned_engineer
- Composite index: `(asset_id, created_at DESC)`

**Module**: Complete complaint module at `src/complaint/`
- Domain errors (`ComplaintError`) with conversion to `AuthError`
- Models (`Complaint`, `CreateComplaintRequest`, `AssignEngineerRequest`, `ListComplaintsQuery`)
- Repository with pure SQL and compile-time checking
- Service layer with business logic and state validation
- API handlers with thin HTTP layer

**State Machine**:
- `Open` → `Investigating` → `Assigned` → `Resolved` → `Closed`
- Rejection path: `Open` → `Rejected`
- All transitions validated in service layer
- No state skipping allowed

**Business Rules**:
- ✅ Customer name and phone required
- ✅ Description cannot be empty
- ✅ Asset must exist and not be scrapped
- ✅ Only Open/Investigating complaints can be assigned
- ✅ Only Assigned/Investigating complaints can be resolved
- ✅ Only Open complaints can be rejected
- ✅ Only Resolved complaints can be closed

**API Endpoints**:
- `POST /api/v1/complaints` - Create complaint
- `GET /api/v1/complaints` - List with filters (asset_id, outlet_id, status, limit, offset)
- `GET /api/v1/complaints/{id}` - Get by ID
- `PATCH /api/v1/complaints/{id}/assign` - Assign engineer
- `PATCH /api/v1/complaints/{id}/resolve` - Mark as resolved
- `PATCH /api/v1/complaints/{id}/reject` - Reject complaint
- `PATCH /api/v1/complaints/{id}/close` - Close complaint

## Tests

* complaint lifecycle
* state transitions
* asset validation

---

---

# 🟡 SECURITY & GOVERNANCE

Now that data exists, secure it.

---

---

# ✅ Phase 12 — Organization Structure (Hierarchy Only)

**Status:** ✅ **COMPLETE**

## Goal

Structural modeling of business ownership and responsibility. Pure hierarchy, no permissions.

## Tasks

* [x] Extend metadata with `OrganizationId` and `OrganizationType`
* [x] Create `organizations` table with hierarchy support (parent_id)
* [x] Create `user_org_assignments` table (many-to-many)
* [x] Add unique constraint for single root company
* [x] Implement org module (models, repo, service, errors, API)
* [x] Enforce cycle detection and parent validation
* [x] Implement soft delete logic
* [x] Register routes at `/api/v1/orgs`

> **Status**: ✅ Completed.
> Implemented pure structural hierarchy with cycle detection and assignment management.

## Result

**Metadata**:
- `OrganizationId`: Newtype wrapper
- `OrganizationType`: Company, Region, Outlet, ServiceHead, Fallback, Warehouse

**Database**:
- `organizations` table: id, name, type, parent_id, timestamps, deleted_at
- `user_org_assignments` table: user_id, org_id (PK)
- Unique constraint: Only one active `company` type allowed
- Indexes: parent_id, type, deleted_at, user_id, org_id

**Module**: Complete org module at `src/org/`
- Domain errors (`OrgError`) mapped to `AuthError` (reusing NotFound)
- Models (`Organization`, `CreateOrgRequest`, `UserOrgAssignment`)
- Repository with pure SQL operations
- Service layer with **cycle detection** (BFS/DFS check)
- API handlers for CRUD and assignments

**Features**:
- ✅ Create/Update/Delete organizations
- ✅ Assign/Unassign users to organizations
- ✅ List organizations (with filters & recursion support via parent_id)
- ✅ List users for an org / List orgs for a user
- ✅ Prevent self-parenting and circular hierarchies
- ✅ Soft delete support

## Tests

* org creation and hierarchy
* cycle detection
* user assignment
* logical constraints

---

---

# Phase 13 — IAM Core

## Goal

Authorization.

## Tasks

* permission registry
* effective permissions
* `can(actor, action, target)`

---

---

# Phase 14 — Audit Log

## Goal

Immutable events.

## Tasks

* append-only audit table
* middleware logging
* transition logging

---

# 🔵 WORKFLOW ENGINE


Now orchestration.

---

---

# Phase 15 — Workflow Engine (Generic)

## Goal

Reusable workflow system.

## Tasks

* states
* transitions
* guards
* validation
* versioning

## Result

Generic engine operational.

---

---

# Phase 16 — Workflow + IAM Integration

## Goal

Secure transitions.

## Tasks

* permission checks inside engine

---

---

# 🟣 BUSINESS AUTOMATION

Now we finally implement real flows.

---

---

# Phase 17 — Warranty Flow

## Goal

Complete warranty lifecycle.

## Tasks

* warranty model
* all metadata fields
* battery test results
* HRD tests
* activity timeline
* workflow states
* linkage: asset + outlet + complaint

## Result

Warranty system works end-to-end.

---

---

# Phase 18 — Evidence & Attachments

## Goal

Files.

## Tasks

* MinIO
* presigned uploads
* metadata storage

---

---

# Phase 19 — Reporting & Analytics

## Goal

Read-only dashboards.

## Tasks

* aggregate queries
* reporting endpoints

---

---

# Phase 20 — API Hardening

## Goal

Production safety.

## Tasks

* validation
* rate limits
* sanitization
* error normalization

---

---

# Phase 21 — Mobile (Expo)

## Goal

Field app.

---

---

# Phase 22 — Web Dashboard (Vite)

## Goal

Admin UI.

---

---

# Phase 23 — Integration Testing

## Goal

Full system tests.

---

---

# Phase 24 — Production Readiness

## Goal

Deployment.

## Tasks

* Docker
* backups
* monitoring
* logs

---

---

# Phase 25 — Refactor & Polish

## Goal

Clean & stable v1.

## Tasks

* remove hacks
* tighten types
* performance tuning

---

---

# Development Rule

Finish → test → commit → tag

Always.

No shortcuts.

