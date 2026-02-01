

# 📘 SYREX — Development Phases

## Purpose

This document defines the step-by-step development plan for Syrex.

Goals:

* avoid overwhelm
* ship incrementally
* keep system always runnable
* validate each layer before adding complexity
* test after every phase

After each phase:

1. server compiles
2. tests pass
3. minimal API works
4. manual verification via Postman

Never start next phase until current one is stable.

---

---

# Phase 0 — Repo & Foundation

### Goal

Prepare structure only.

### Tasks

* [x] create monorepo layout
* [x] backend folder
* [x] Rust project init
* [x] add docs
* [x] add .agent skills
* [x] basic config system

> **Status**: ✅ Completed.
> Monorepo established, backend scaffolding initialized, and basic configuration system verified.

### Result

* project compiles
* empty server runs

---

---

# Phase 1 — Server Skeleton

### Goal

Minimal HTTP server running.

### Tasks

* [x] setup Actix Web
* [x] health route `/health`
* [x] config loader
* [x] logging

> **Status**: ✅ Completed.
> Actix Web server running with structured logging and environment-based configuration. Health check verified.

### Result

* server boots
* `/health` returns OK

### Tests

* health endpoint test

---

---

# Phase 2 — Database Foundation

### Goal

Database connectivity only.

### Tasks

* [x] integrate PostgreSQL
* [x] setup SQLx
* [x] connection pool
* [x] migrations system

> **Status**: ✅ Completed.
> PostgreSQL connected via SQLx pool. Migrations infrastructure in place and initial migrations successfully run.

### Result

* DB connects
* migration runs

### Tests

* DB connection test

---

---

# Phase 3 — Auth Core (Identity Only)

### Goal

Basic login system.

### Tasks

* [x] users table
* [x] password hashing
* [x] login endpoint
* [x] session creation
* [x] session middleware

> **Status**: ✅ Completed.
> Secure login flow implemented with Argon2 hashing and cookie-based session management. Middleware injects Identity.

### Result

* login works
* session cookie works

### Tests

* login success/failure
* session validation

---

---

# Phase 4 — Users & Profiles

### Goal

User management.

### Tasks

* [x] profile model
* [x] CRUD APIs
* [x] admin creates users

> **Status**: ✅ Completed.
> User profile management (get/update) implemented. Registration flow enabled.

### Result

* create/update users

### Tests

* user CRUD tests

---

---

# Phase 5 — Session Hardening

### Goal

Secure session lifecycle and cookie management.

### Tasks

* [x] session rotation (prevent fixation)
* [x] cleanup expired sessions task
* [x] harden cookies (HttpOnly, SameSite)
* [x] strict middleware separation
* [x] db indexes for sessions

> **Status**: ✅ Completed.
> Session hardening applied: strict rotation on login, background cleanup, and secure cookie attributes.

---

---

# Phase 6 — Organization Structure

### Goal

Hierarchy only.

### Tasks

* [ ] nodes
* [ ] parent-child tree
* [ ] assignments

### Result

* org tree exists

### Tests

* create hierarchy
* assign users

---

---

# Phase 7 — IAM Core

### Goal

Authorization engine.

### Tasks

* [ ] permissions registry
* [ ] node permissions
* [ ] effective permissions
* [ ] `can(actor, action, target)`

### Result

* permission checks work

### Tests

* allow/deny tests

---

---

# Phase 8 — Audit Log

### Goal

Immutable logging.

### Tasks

* [ ] append-only events
* [ ] audit service
* [ ] middleware logging

### Result

* every action logged

### Tests

* audit entries verified

---

---

# Phase 9 — Workflow Engine (Core)

### Goal

Generic workflow engine only.

### Tasks

* [ ] work item model
* [ ] states
* [ ] transitions
* [ ] guards
* [ ] transition validation
* [ ] versioning

### Result

* generic work moves through states

### Tests

* valid transitions pass
* invalid fail

---

---

# Phase 10 — Workflow + IAM Integration

### Goal

Secure transitions.

### Tasks

* [ ] permission checks inside engine
* [ ] actor-based validation

### Result

* only allowed actors can transition

### Tests

* unauthorized transitions blocked

---

---

# Phase 11 — Warranty Flow (First Real Use Case)

### Goal

First business workflow.

### Tasks

* [ ] warranty flow definition
* [ ] states
* [ ] guards
* [ ] metadata

### Result

* warranty ticket lifecycle works

### Tests

* full lifecycle test

---

---

# Phase 12 — Evidence & Attachments

### Goal

File support.

### Tasks

* [ ] integrate MinIO
* [ ] presigned uploads
* [ ] metadata storage

### Result

* upload images/tests

### Tests

* upload/download works

---

---

# Phase 13 — Assets (Inventory Foundation)

### Goal

Asset tracking.

### Tasks

* [ ] products
* [ ] serials
* [ ] ownership
* [ ] ledger

### Result

* assets tracked safely

### Tests

* ownership invariants

---

---

# Phase 14 — Reporting Basics

### Goal

Read-only analytics.

### Tasks

* [ ] simple queries
* [ ] reports endpoints

### Result

* basic dashboards possible

### Tests

* report correctness

---

---

# Phase 15 — API Hardening

### Goal

Security & stability.

### Tasks

* [ ] rate limits
* [ ] validation
* [ ] input sanitation
* [ ] better errors

### Result

* production-safe API

---

---

# Phase 16 — Mobile (Expo) Skeleton

### Goal

Field app base.

### Tasks

* [ ] Expo init
* [ ] login screen
* [ ] fetch tickets

### Result

* mobile connects

---

---

# Phase 17 — Web Dashboard (Vite)

### Goal

Admin UI.

### Tasks

* [ ] Vite + React
* [ ] basic dashboard
* [ ] CRUD screens

### Result

* web admin usable

---

---

# Phase 18 — Integration Testing

### Goal

System-wide validation.

### Tasks

* [ ] end-to-end flows
* [ ] warranty scenario tests
* [ ] permission tests

### Result

* full flow verified

---

---

# Phase 19 — Production Readiness

### Goal

Deployment ready.

### Tasks

* [ ] Docker
* [ ] environment configs
* [ ] backups
* [ ] logs
* [ ] monitoring

### Result

* deployable system

---

---

# Phase 20 — Polish & Refactor

### Goal

Clean code.

### Tasks

* [ ] refactor modules
* [ ] remove hacks
* [ ] improve types
* [ ] performance tuning

### Result

* stable v1 release

---

---

# Development Rule

Never skip phases.

Finish → test → commit → tag.

Only then move forward.



