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

# Phase 10 — Outlet / Distributor Management

## Goal

Business partners.

## Tasks

* outlet model
* legal info
* GST / PAN / Aadhaar
* bank details
* hierarchy (distributor → dealer)
* CRUD APIs

## Result

Outlets own inventory.

## Tests

* outlet CRUD

---

---

# Phase 11 — Customer Complaint System

## Goal

Customer issue intake.

## Tasks

* complaint model
* customer details
* assigned ASI
* assigned engineer
* serial linkage
* description
* request type

## Result

Complaints tracked.

## Tests

* complaint lifecycle

---

---

# 🟡 SECURITY & GOVERNANCE

Now that data exists, secure it.

---

---

# Phase 12 — Organization Structure

## Goal

Hierarchy only.

## Tasks

* org nodes
* parent-child tree
* user assignments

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

