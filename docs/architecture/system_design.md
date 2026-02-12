# 📘 SYREX — SYSTEM DESIGN DOCUMENT (Core Architecture)

## Purpose

Syrex is a **deterministic operations control system** for organizations that need:

* accountability
* structured workflows
* permissioned actions
* auditable history
* field execution tracking

It replaces:

* informal communication
* manual tracking
* trust-based decisions

With:

* rules
* state machines
* explicit ownership
* provable history

---

# 1. Core Philosophy

Syrex follows these principles:

### 1. Deterministic

Same input always produces the same output.

No hidden behavior.
No implicit access.
No “magic”.

---

### 2. Permission-first

Every action must be explicitly allowed.

If not allowed → impossible.

Not discouraged.
Not warned.
Impossible.

---

### 3. Append-only truth

Facts are never rewritten.

History is never modified.

Everything is traceable.

---

### 4. Generic engine

Business features (warranty, sales, inventory) are NOT separate systems.

They are configurations running on a shared engine.

---

### 5. Backend-first

System correctness must be verifiable without any UI.

API is the source of truth.

---

---

# 2. High-Level System Structure

Syrex consists of four core subsystems:

```
Organization Structure
        ↓
IAM (Permissions)
        ↓
Workflow Engine
        ↓
Evidence / Audit Log
```

Everything builds on top of these four.

---

---

# 3. Subsystem Responsibilities

---

## 3.1 Organization Structure

### Responsibility

Represents the company hierarchy.

Defines:

* positions
* reporting lines
* assignment of users to positions

### Purpose

Answers:

> Who belongs where in the organization?

### Notes

* purely structural
* contains no business logic
* independent of warranty/sales/inventory

---

---

## 3.2 IAM (Authorization Layer)

### Responsibility

Controls who can perform which actions on which targets.

### Purpose

Answers:

> Is this actor allowed to perform this action on this resource?

### Rules

* allow-only model
* no implicit access
* no deny overrides
* absence of permission = forbidden

### Behavior

Every protected action must pass IAM checks before execution.

IAM does NOT know about business flows.
It only validates authority.

---

---

## 3.3 Workflow Engine (Core Brain)

### Responsibility

Manages all work in the system.

This is the heart of Syrex.

### Concept

Everything is treated as:

👉 a **Work Item**

Examples:

* warranty ticket
* sales visit
* inspection
* stock request
* installation job

All are the same concept internally.

---

### A Work Item contains:

* type
* current state
* assigned actor
* metadata
* workflow version reference

---

### Engine responsibilities

The engine:

* creates work
* assigns work
* moves states
* validates transitions
* enforces guards
* checks permissions
* logs all actions

---

### Deterministic rule

A transition is allowed only if:

1. transition exists
2. actor has permission
3. guard conditions pass

Otherwise rejected.

---

### Important

The engine does NOT know:

* warranty logic
* sales logic
* inventory logic

It only knows:

* states
* transitions
* rules

Business behavior is defined as configuration.

---

---

## 3.4 Evidence / Audit Log

### Responsibility

Records all decisions and actions.

### Purpose

Answers:

> What happened, who did it, and why was it allowed?

### Characteristics

* append-only
* immutable
* chronological
* never edited

### Used for

* audits
* dispute resolution
* debugging
* compliance

---

---

# 4. Workflow Model

---

## 4.1 What is a Workflow?

A workflow is:

👉 a deterministic state machine

Defined by:

* states
* transitions
* guards
* permission requirements

---

## 4.2 Example (Warranty)

States:

```
Created
Assigned
Visited
EvidenceUploaded
Reviewing
ApprovedFix
ApprovedReplace
Closed
```

Transitions:

```
Created → Assigned
Assigned → Visited
Visited → EvidenceUploaded
EvidenceUploaded → Reviewing
Reviewing → ApprovedFix | ApprovedReplace
Approved → Closed
```

Guards:

* evidence required before review
* only managers can approve

---

The engine simply enforces these rules.

---

---

# 5. Versioned Workflows (Critical)

Workflows are versioned.

### Rule

Each work item is permanently tied to the workflow version it was created with.

### Why

Flows change over time.

Old tickets must remain valid and historically accurate.

### Behavior

* old tickets → old flow
* new tickets → new flow

History is never rewritten.

---

---

# 6. Business Modules as Configurations

Syrex does NOT implement separate modules.

Instead:

### Warranty

= workflow preset + rules

### Sales

= workflow preset + rules

### Inventory

= workflow preset + rules

### Future modules

= new workflow definitions

---

### Key idea

Engine = constant
Flows = changeable

This prevents:

* schema rewrites
* duplicated logic
* coupling
* refactors

---

---

# 7. Assets (Inventory Foundation)

### Responsibility

Represents real-world objects tracked by the system.

Examples:

* SKUs
* products
* serials
* devices

### Purpose

Provides:

> What exists and who owns it?

### Rules

* single source of truth
* ownership must be explicit
* changes must be logged

Assets integrate with workflows when actions affect physical goods.

---

---

# 8. System Characteristics

Syrex should feel:

* strict
* predictable
* boring
* explicit
* safe

Not:

* magical
* flexible at runtime
* clever
* implicit

Boring systems are reliable systems.

Reliability is the goal.

---

---

# 9. One-Sentence Definition

If asked:

### What is Syrex?

> Syrex is a permissioned workflow engine with audit history for managing organizational operations.

---

---

# 10. Mental Model

Think of Syrex as:

* Organization → structure
* IAM → authority
* Workflow → actions
* Audit → proof

Or simpler:

👉 **Structure + Rules + State + History**

That is the entire system.

Nothing else is fundamental.

