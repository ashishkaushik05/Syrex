# SYREX — Backend Coding Rules

Purpose:
This document defines how backend code must be written.

These rules exist to keep the system:

- predictable
- safe
- easy to reason about
- easy to refactor
- free from hidden behavior

If code violates these rules, it must be rewritten.

Correctness always beats cleverness.

---

# 1. General Philosophy

We prefer:

- boring code
- explicit behavior
- small modules
- deterministic logic

We avoid:

- magic
- clever tricks
- implicit behavior
- shortcuts

If something feels “smart”, it is probably wrong.

Backend infrastructure should feel simple and obvious.

---

# 2. Project Structure

Every domain follows this pattern:

```

module/
models.rs
repo.rs
service.rs
errors.rs

```

Responsibilities:

models.rs  → types only  
repo.rs    → DB only  
service.rs → business logic only  
errors.rs  → module errors only  

Never mix responsibilities.

---

# 3. Business Logic Placement

ALL decisions must live inside `service.rs`.

Never put logic in:

- repo
- API handlers
- middleware
- DB layer

Bad:

```

repo.approve_if_valid(...)

```

Good:

```

service.approve(...)
repo.update(...)

```

Services think. Repos store.

---

# 4. Function Design

Functions must:

- do one thing
- be short (<40 lines)
- return Result when failure possible
- avoid side effects
- be deterministic

Prefer:

```

fn assign() -> Result<()>

```

Avoid:

```

fn assign() -> bool

```

Errors must be explicit.

---

# 5. Error Handling

Always:

- use Result<T, E>
- use `?`
- create domain-specific errors

Avoid:

- unwrap
- expect
- panic
- silent failure

Bad:

```

value.unwrap()

```

Good:

```

let value = repo.get(id)?;

```

---

# 6. Type Design

Types must encode business rules.

Prefer:

- enums for states
- newtypes for IDs
- structs with explicit fields

Avoid:

- strings for states
- bool flags for workflow state
- HashMap for domain logic

Bad:

```

state: String

```

Good:

```

enum State { Created, Assigned, Closed }

```

Illegal states should be impossible to represent.

---

# 7. Database Rules

Repositories must:

- only perform CRUD
- contain SQL only
- contain zero business rules

No conditionals.
No decisions.

Repo should feel "dumb".

If repo contains logic, architecture is broken.

---

# 8. API Layer Rules

API must be thin.

Only:

- parse input
- call service
- return output

Never:

- make decisions
- check permissions
- enforce business rules

API is glue, not logic.

---

# 9. File Size

Prefer:

- many small files

Avoid:

- large files (>500 lines)

If a file grows large, split it.

Small modules are easier to reason about.

---

# 10. Readability First

Prefer:

- explicit code
- clear names
- simple flow

Avoid:

- nested logic
- clever tricks
- macros
- metaprogramming

Future maintainers must understand code in seconds.

---

# Final Rule

If unsure:

Choose the most explicit, boring, and safe solution.

Boring code scales.
Clever code breaks.

