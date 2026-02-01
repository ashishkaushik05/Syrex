# 📘 SYREX — Business Domain Reference

## Purpose

This document defines the **business vocabulary** and **core entities** used across Syrex.

It exists to:

- prevent inconsistent naming
- avoid duplicate concepts
- freeze the domain language early
- reduce future database refactors
- guide backend + frontend + mobile teams

If something is unclear → update this document first, then code.

---

# Core Philosophy

Syrex is built around:

👉 Assets  
👉 Ownership  
👉 Workflows  
👉 Authorization  

Everything in the system maps to one of these.

---

# Entity Map (Big Picture)

Product → Asset → Outlet → Warranty/Complaint → Workflow → Audit

Organization + IAM control **who can act**.

---

---

# 🔹 Product

## What is it?

A sellable item definition (not a physical unit).

Examples:
- Battery model
- Inverter model
- Charger

## Owns

- SKU
- name
- category
- price
- tax
- warranty policy
- dimensions
- brand

## Does NOT include

❌ serial numbers  
❌ ownership  
❌ stock  

Those belong to Assets / Inventory.

---

---

# 🔹 Asset (Serialized Unit)

## What is it?

A physical manufactured unit.

Example:
Battery with serial `31YDAPIC102255`

## Owns

- serial_key
- product_id
- manufacture_date
- ownership
- condition
- lifecycle status

## Lifecycle

Manufactured  
→ Warehouse  
→ Outlet  
→ Customer  
→ Warranty/Return  
→ Scrap/Replace

---

---

# 🔹 Inventory

## What is it?

Stock tracking for assets at a location.

## Owns

- outlet_id
- asset_id
- quantity (or 1 for serialized)
- ledger entries (movements)

## Purpose

Tracks:
- in stock
- issued
- returned
- damaged
- replaced

Inventory must be **auditable**.

---

---

# 🔹 Outlet (Distributor / Dealer)

## What is it?

A business partner that:

- holds inventory
- sells products
- raises complaints
- raises warranty claims

## Owns

- contact info
- address
- tax details
- bank details
- assigned sales person
- region

## Can

- receive stock
- transfer stock
- submit claims
- view their history

---

---

# 🔹 Warranty Claim

## What is it?

A workflow-driven ticket for faulty assets.

## References

- asset
- outlet
- test data
- attachments
- decision history

## Typical Flow

Initiated  
→ Received  
→ Testing  
→ Approved / Rejected  
→ Replacement  
→ Closed

## Important

Warranty = Workflow  
Never hardcode logic outside the workflow engine.

---

---

# 🔹 Complaint

## What is it?

Customer issue not always warranty-related.

Example:
- installation problem
- service visit
- diagnosis

May later convert into:
→ Warranty Claim

---

---

# 🔹 Organization

## What is it?

Company hierarchy.

Examples:
- Regions
- Warehouses
- Teams
- Managers
- Engineers

## Used for

- assignment
- routing
- IAM permissions

NOT business ownership.

---

---

# 🔹 Identity (Auth)

## What is it?

Login account.

Owns:
- phone/email
- password
- sessions

Used only for authentication.

Do NOT store business logic here.

---

---

# 🔹 Roles (Business)

Examples:

- Admin
- Distributor
- ASI
- Engineer
- Sales
- Warehouse

Used for permissions + assignment.

---

---

# 🔹 Metadata

Shared enums/types used across modules:

Examples:

- ClaimStatus
- RequestType
- Region
- AssetCondition
- RecordStatus

All defined inside:

src/business/metadata.rs

Rules:

✅ enums only  
✅ no business logic  
❌ no DB code  
❌ no services  

---

---

# Relationships Summary

Product
  ↓
Asset
  ↓
Inventory (location)
  ↓
Outlet
  ↓
Warranty / Complaint (workflow)

Organization + IAM
  ↑ controls who acts

Audit logs everything.

---

---

# Golden Rules

1. Product is a template
2. Asset is real physical unit
3. Inventory tracks movement
4. Warranty is workflow
5. Auth ≠ Business
6. Metadata centralized

If confused → follow these rules.

