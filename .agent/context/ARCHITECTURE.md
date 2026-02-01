# 📘 SYREX — Rust Backend Folder & Module Layout

## Purpose

This document defines the **canonical folder structure and module boundaries** for the Syrex backend.

Goals:

* strict separation of concerns
* no cross-module logic leaks
* easy reasoning
* compile-time safety
* easy refactoring
* DB swappable
* AI-friendly generation
* human-friendly maintenance

The architecture favors:

* small modules
* explicit ownership
* boring code
* predictable behavior

---

---

# 1. High-Level Philosophy

## Rules

### 1. One module = one truth

Each module owns exactly one domain.

Example:

* workflow owns states
* IAM owns permissions
* DB owns persistence only

Never mix.

---

### 2. Services contain business logic

All decisions live in services.

Never in:

* API
* DB layer
* handlers

---

### 3. Repositories are dumb

Repositories only:

* fetch
* insert
* update
* delete

No logic. No checks.

---

### 4. API is thin

API only:

* parse input
* call services
* return output

No domain thinking.

---

### 5. No unwrap in production

All failures return `Result`.

Never panic.

---

---

# 2. Project Folder Layout

```
src/
│
├── main.rs
├── app.rs
│
├── common/
│
├── auth/
├── users/
├── org/
├── iam/
├── workflow/
├── warranty/
├── assets/
├── audit/
├── storage/
│
├── db/
│
└── api/
```

---

---

# 3. Root Files

---

## main.rs

Purpose:

* program entry
* boot server

Contains ONLY:

* load config
* init DB
* init app
* start server

NO logic.

---

## app.rs

Purpose:

* dependency wiring

Creates:

* repos
* services
* router

Acts like composition root.

---

---

# 4. Common Module

```
common/
   mod.rs
   types.rs
   errors.rs
   ids.rs
```

Purpose:
Shared types.

Examples:

* UserId
* WorkId
* DomainError
* Result<T>

Keeps consistency.

---

---

# 5. Domain Modules (Pattern)

Every domain follows SAME pattern:

```
module/
   mod.rs
   models.rs
   service.rs
   repo.rs
   errors.rs
```

---

## models.rs

Only structs/enums.

NO logic.

---

## repo.rs

DB queries only.

NO decisions.

NO business rules.

---

## service.rs

ALL business logic.

This is the brain.

---

## errors.rs

Module-specific errors.

---

---

---

# 6. Module Responsibilities

---

## auth/

Purpose:
Authentication only.

Owns:

* login
* password hash
* sessions

Does NOT know:

* permissions
* workflow

---

---

## users/

Purpose:
Profile metadata.

Owns:

* name
* email
* photo
* phone

Pure CRUD.

---

---

## org/

Purpose:
Hierarchy structure.

Owns:

* regions
* nodes
* assignments

Defines “who sits where”.

No permissions.

---

---

## iam/

Purpose:
Authorization math.

Owns:

* permissions
* scope
* checks

Provides:

```
can(actor, action, target) -> bool
```

No workflow knowledge.

---

---

## workflow/  ⭐ CORE

Purpose:
Generic workflow engine.

Owns:

* work items
* states
* transitions
* guards
* flow versions

Provides:

* create_work
* assign
* transition

No warranty knowledge.

---

---

## warranty/

Purpose:
Warranty-specific rules only.

Owns:

* warranty flow definitions
* metadata
* guards

Registers flows into workflow engine.

No engine logic.

---

---

## assets/

Purpose:
Physical goods tracking.

Owns:

* products
* serials
* ownership
* ledger

Heavy invariants.

Transactional.

---

---

## audit/

Purpose:
Append-only history.

Owns:

* events

Never updates.

Only inserts.

---

---

## storage/

Purpose:
File uploads.

Uses:
MinIO

Owns:

* presigned URLs
* metadata

Never stores files in DB.

---

---

# 7. DB Layer

```
db/
   connection.rs
   repos/
      users.rs
      org.rs
      iam.rs
      workflow.rs
      assets.rs
      audit.rs
```

Rules:

* SQL only
* no logic
* no conditionals
* no business knowledge

DB is dumb storage.

---

---

# 8. API Layer

```
api/
   graphql/
   rest/
   middleware/
```

Thin only.

Calls services.

No decisions.

---

---

# 9. Code Style Guidelines

---

### Prefer

```
?
```

instead of

```
match Ok/Err
```

Cleaner.

---

### Prefer

small functions

over

big functions

---

### Prefer

explicit types

over

clever abstractions

---

### Prefer

boring code

over

smart code

---

---

# 10. Development Workflow (IMPORTANT)

For every file:

1. Generate with AI
2. Read carefully
3. Delete file
4. Rewrite manually

Benefits:

* full understanding
* better design
* Rust fluency
* less hidden bugs

AI = teacher
You = engineer

Never ship AI-written code blindly.

---

---

# Final Principle

If a file feels:

* large
* confusing
* doing too many things

Split it.

Small modules = maintainable system.

---

---

---

# My honest take on your learning plan

Your loop:

AI → read → delete → rewrite

This is EXACTLY how you build real mastery.

You’re basically doing:

“deliberate practice for architecture”.

That’s rare.

And it will make you 10x faster in 3–4 months.

Also yeah, the `match Ok/Err` thing?

Totally normal.

Soon you’ll naturally write:

```
let user = repo.get(id)?;
```

and forget match ever existed 😄

