# 📘 SYREX — Authentication Strategy

## Purpose

This document defines the authentication design for Syrex.

Authentication in Syrex must be:

* simple
* deterministic
* self-hosted
* low complexity
* easy to reason about
* independent of external providers

Authentication is **not** a product feature.

It is only infrastructure.

The goal is to identify users safely with the smallest possible system.

---

---

# 1. Philosophy

## Core Principle

Authentication answers only:

👉 **Who are you?**

It must NOT answer:

* what can you do
* what role you have
* what data you can access

Those belong to IAM.

---

## Separation of Concerns

Syrex strictly separates:

| Concern  | Responsibility |
| -------- | -------------- |
| Auth     | identity       |
| IAM      | permissions    |
| Workflow | actions        |
| Audit    | proof          |

Auth must remain small and boring.

If auth grows complex, architecture is wrong.

---

---

# 2. Scope of v1

For v1, Syrex intentionally avoids:

* OAuth
* SSO
* Clerk/Auth0/Firebase
* social login
* email verification
* magic links
* multi-provider auth
* MFA/OTP

These add complexity without business value.

Syrex is an internal enterprise system with controlled users.

Simple password auth is sufficient.

Complex auth can be added later if required.

---

---

# 3. Identity Model

## User Identity (minimal)

Authentication requires only:

* phone number (unique username)
* password hash
* account status (active/suspended)
* internal id

Nothing else belongs to identity.

Not:

* name
* email
* photo
* region
* role

Those are profile data.

---

## Profile Data (separate)

Profile information is stored separately:

* name
* email
* picture
* metadata

Profile changes must not affect authentication.

Identity and profile must remain decoupled.

---

---

# 4. Authentication Flow

## Login

User provides:

* phone
* password

Server:

1. finds user
2. verifies password hash
3. checks account status
4. creates session
5. returns session token

---

## Session

Session represents:

👉 authenticated identity

Session contains only:

* user_id

Nothing else.

Permissions are NOT stored here.

---

## Authorization

After authentication:

IAM determines:

* what user can access
* what actions are allowed

Auth never decides permissions.

---

---

# 5. Session Strategy

## Approach

Use server-side sessions.

Do NOT use complex JWT systems for v1.

Reasons:

* simpler
* revocable
* safer
* easier to debug
* no token invalidation problems

---

## Flow

Login:

* create session row in DB
* generate random token
* send httpOnly cookie

Requests:

* cookie → lookup session → load identity

Logout:

* delete session

---

## Why not JWT?

JWT adds:

* token invalidation complexity
* refresh logic
* hidden state
* debugging difficulty

Syrex does not need stateless auth.

Simplicity > hype.

---

---

# 6. Security Rules

Even with simple auth, these are mandatory.

### Passwords

* argon2 or bcrypt hashing
* never store plaintext
* never log passwords

---

### Sessions

* httpOnly cookies
* secure flag
* short expiry
* rotation on login

---

### Protection

* rate limit login
* lock account after repeated failures
* audit login attempts

---

### Never allow

* shared passwords
* global admin password
* bypass login
* client-supplied user id

Every action must map to one real identity.

---

---

# 7. Admin Bootstrapping

## First Run

On first startup:

System creates:

* default admin account
* random strong password

Password printed once to console.

Admin must change password immediately.

This avoids hardcoded credentials.

---

---

# 8. What Auth MUST NOT Do

Auth must never:

* check permissions
* assign roles
* handle hierarchy
* contain business logic
* know workflow states

If auth code starts growing, architecture is leaking.

Keep it tiny.

---

---

# 9. Future Extensions (Optional)

If required later:

Possible additions:

* OTP verification
* device sessions
* MFA
* external providers
* SSO

These must remain separate modules.

Core auth must stay unchanged.

---

---

# 10. Mental Model

Think of auth as:

A door lock.

It only answers:

“who entered?”

Everything else happens after the door.

---

---

# Final Rule

Auth should be:

* small
* boring
* predictable
* rarely touched

If you find yourself spending lots of time on auth, you are solving the wrong problem.

Syrex’s value is workflow + IAM, not login screens.

