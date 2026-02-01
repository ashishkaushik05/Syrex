# 📘 SYREX — Business Implementation Plan

This document explains HOW to implement the domain defined in business_domain.md.

Never skip layers.

---

# Folder Layout

src/business/

    metadata.rs
    product/
    asset/
    inventory/
    outlet/
    complaint/
    warranty/

Each module:

    models.rs
    repo.rs
    service.rs
    handlers.rs
    errors.rs

---

# Phase Order (Correct Build Order)

1. metadata
2. product
3. asset
4. inventory
5. outlet
6. complaint
7. warranty
8. workflow engine integration

Warranty LAST because depends on all.

---

# metadata.rs rules

Only:

- enums
- small value types
- constants

Never:

❌ services
❌ DB
❌ logic

---

# Warranty Special Rule

Warranty MUST NOT contain business decisions directly.

All:

- status changes
- approvals
- transitions

MUST go through workflow engine.

---

# Implementation Pattern

Handlers → Service → Repo → DB

Handlers: HTTP only  
Service: rules  
Repo: SQL only  

---

# Migration Strategy

Before coding:

1. update business_domain.md
2. add migration
3. create models
4. write repo
5. write service
6. write handlers

Never reverse this order.

---

# Final Rule

If adding new column requires changing 5 files:
Good. That means architecture is correct.

If change is "easy but messy":
You broke separation.
