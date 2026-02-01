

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

* create monorepo layout
* backend folder
* Rust project init
* add docs
* add .agent skills
* basic config system

### Result

* project compiles
* empty server runs

---

---

# Phase 1 — Server Skeleton

### Goal

Minimal HTTP server running.

### Tasks

* setup Actix Web
* health route `/health`
* config loader
* logging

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

* integrate PostgreSQL
* setup SQLx
* connection pool
* migrations system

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

* users table
* password hashing
* login endpoint
* session creation
* session middleware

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

* profile model
* CRUD APIs
* admin creates users

### Result

* create/update users

### Tests

* user CRUD tests

---

---

# Phase 5 — Organization Structure

### Goal

Hierarchy only.

### Tasks

* nodes
* parent-child tree
* assignments

### Result

* org tree exists

### Tests

* create hierarchy
* assign users

---

---

# Phase 6 — IAM Core

### Goal

Authorization engine.

### Tasks

* permissions registry
* node permissions
* effective permissions
* `can(actor, action, target)`

### Result

* permission checks work

### Tests

* allow/deny tests

---

---

# Phase 7 — Audit Log

### Goal

Immutable logging.

### Tasks

* append-only events
* audit service
* middleware logging

### Result

* every action logged

### Tests

* audit entries verified

---

---

# Phase 8 — Workflow Engine (Core)

### Goal

Generic workflow engine only.

### Tasks

* work item model
* states
* transitions
* guards
* transition validation
* versioning

### Result

* generic work moves through states

### Tests

* valid transitions pass
* invalid fail

---

---

# Phase 9 — Workflow + IAM Integration

### Goal

Secure transitions.

### Tasks

* permission checks inside engine
* actor-based validation

### Result

* only allowed actors can transition

### Tests

* unauthorized transitions blocked

---

---

# Phase 10 — Warranty Flow (First Real Use Case)

### Goal

First business workflow.

### Tasks

* warranty flow definition
* states
* guards
* metadata

### Result

* warranty ticket lifecycle works

### Tests

* full lifecycle test

---

---

# Phase 11 — Evidence & Attachments

### Goal

File support.

### Tasks

* integrate MinIO
* presigned uploads
* metadata storage

### Result

* upload images/tests

### Tests

* upload/download works

---

---

# Phase 12 — Assets (Inventory Foundation)

### Goal

Asset tracking.

### Tasks

* products
* serials
* ownership
* ledger

### Result

* assets tracked safely

### Tests

* ownership invariants

---

---

# Phase 13 — Reporting Basics

### Goal

Read-only analytics.

### Tasks

* simple queries
* reports endpoints

### Result

* basic dashboards possible

### Tests

* report correctness

---

---

# Phase 14 — API Hardening

### Goal

Security & stability.

### Tasks

* rate limits
* validation
* input sanitation
* better errors

### Result

* production-safe API

---

---

# Phase 15 — Mobile (Expo) Skeleton

### Goal

Field app base.

### Tasks

* Expo init
* login screen
* fetch tickets

### Result

* mobile connects

---

---

# Phase 16 — Web Dashboard (Vite)

### Goal

Admin UI.

### Tasks

* Vite + React
* basic dashboard
* CRUD screens

### Result

* web admin usable

---

---

# Phase 17 — Integration Testing

### Goal

System-wide validation.

### Tasks

* end-to-end flows
* warranty scenario tests
* permission tests

### Result

* full flow verified

---

---

# Phase 18 — Production Readiness

### Goal

Deployment ready.

### Tasks

* Docker
* environment configs
* backups
* logs
* monitoring

### Result

* deployable system

---

---

# Phase 19 — Polish & Refactor

### Goal

Clean code.

### Tasks

* refactor modules
* remove hacks
* improve types
* performance tuning

### Result

* stable v1 release

---

---

# Development Rule

Never skip phases.

Finish → test → commit → tag.

Only then move forward.



