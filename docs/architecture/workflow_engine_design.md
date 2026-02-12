


# SYREX — Workflow Engine Design

Purpose:
This document defines the design and rules for the Syrex Workflow Engine.

The Workflow Engine is the core of the system.

All business processes (warranty, sales, inventory, etc.) run on top of this engine.

The engine must remain:

- generic
- deterministic
- predictable
- reusable

No business-specific logic is allowed inside the engine.

---

# 1. Core Idea

Everything in Syrex is modeled as:

👉 Work

Examples:

- warranty ticket
- service visit
- stock request
- installation job
- inspection

These are not separate systems.

They are simply:

Work Items moving through states.

---

# 2. Definitions

## Work Item

Represents a unit of work.

Contains:

- id
- type
- current_state
- assigned_actor
- target_node
- metadata
- workflow_version

The engine treats all work items the same.

---

## Workflow

A deterministic state machine.

Defined by:

- states
- transitions
- guards
- permission requirements

Workflows are configuration, not code.

---

## Transition

A legal movement between states.

Example:

Assigned → Visited

Transitions must be explicitly defined.

Implicit transitions are forbidden.

---

## Guard

A rule that must pass before a transition.

Examples:

- evidence exists
- actor has permission
- assigned engineer only

If guard fails, transition is rejected.

---

# 3. Deterministic Behavior

The engine must always behave deterministically.

Given:

(current_state, actor, action)

The result must always be the same.

No randomness.
No hidden side effects.

---

# 4. Engine Responsibilities

The engine must:

- create work
- assign work
- transition states
- validate guards
- validate permissions (via IAM)
- log every change

The engine must NOT:

- know warranty logic
- know sales logic
- know inventory logic

All business rules belong outside.

---

# 5. Versioned Workflows

Workflows are immutable and versioned.

When a workflow changes:

- new version created
- old version remains unchanged

Each work item stores:

workflow_version

Old items use old rules.
New items use new rules.

History must never change.

---

# 6. Engine API (Conceptual)

The engine exposes only generic operations:

- create_work
- assign
- transition
- attach_evidence
- get_state

No business-specific functions allowed.

Bad:

approve_warranty()

Good:

transition(work_id, Approve)

---

# 7. Business Modules Integration

Business modules only:

- define workflows
- define guards
- register configurations

Example:

Warranty module defines:

states + transitions + guards

It does NOT modify engine code.

---

# 8. Logging

Every transition must produce an audit event.

Log:

- actor
- action
- from_state
- to_state
- timestamp
- reason

No silent state changes allowed.

---

# 9. Safety Rules

Engine must:

- never skip states
- never auto-transition
- never mutate history
- never allow illegal transitions

All changes must be explicit.

---

# 10. Mental Model

Think of the engine as:

A deterministic workflow machine.

Business modules simply load rule sets into it.

Engine = machine
Workflows = configuration

---

# Final Principle

If you ever feel the need to add:

"special warranty logic inside workflow engine"

Stop.

You are breaking architecture.

Move that logic into the warranty module.

Engine must stay generic forever.
```

