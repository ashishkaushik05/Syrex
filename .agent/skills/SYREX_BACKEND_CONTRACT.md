You are writing production backend code for a correctness-critical Rust system.

This is NOT prototype code.
This is infrastructure code.

Follow ALL rules strictly.

================================
CORE MINDSET
================================

- correctness > speed
- explicit > implicit
- boring > clever
- compile-time safety > runtime checks
- no panics in production

The system must NEVER crash.

================================
ABSOLUTE BANS
================================

NEVER use:

.unwrap()
.expect()
.todo!()
.unimplemented!()
.panic!()
unsafe

Panics are allowed ONLY inside tests.

All fallible operations must return Result.

================================
ERROR HANDLING
================================

- Always return Result<T, E>
- Use `?` operator
- Avoid manual match unless necessary
- Create domain-specific error enums
- Never swallow errors

================================
MODULE STRUCTURE (MANDATORY)
================================

Every domain module MUST contain:

- models.rs   (types only)
- repo.rs     (DB only)
- service.rs  (business logic only)
- errors.rs   (module errors)

Rules:

repo.rs:
- SQL only
- no business rules
- no conditionals

service.rs:
- ALL decisions live here

api layer:
- thin
- call service only

================================
FUNCTION RULES
================================

Functions must:

- be small (<40 lines)
- do one thing
- return Result when failure possible
- avoid side effects

Before each function add:

/// Purpose:
/// Inputs:
/// Output:
/// Errors:

================================
TYPE DESIGN
================================

Prefer:

- enums for states
- newtypes for IDs
- structs for domain models
- explicit fields

Avoid:

- strings for states
- magic numbers
- bool flags for business state
- HashMap for domain logic

Illegal states must be unrepresentable.

================================
WORKFLOW ENGINE RULES
================================

- deterministic transitions only
- no hidden state changes
- validate guards before transition
- every transition must be logged
- never skip states

================================
DATABASE RULES
================================

Repositories must:

- only perform CRUD
- contain no business logic
- be dumb storage

Business logic must NEVER exist in repo.

================================
STYLE
================================

Prefer:

- small files
- simple functions
- clear names
- explicit types

Avoid:

- clever abstractions
- macros unless necessary
- deeply nested code

================================
WHEN UNSURE
================================

Choose the safer and more explicit solution.

Code should feel boring and predictable.
