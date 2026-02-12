# Authentication & Permission System Documentation

## Overview

The Syrex backend uses a session-based authentication system with role-based access control (RBAC) and organization-scoped permissions. This document covers the architecture, middleware ordering, session management, and permission caching behavior.

---

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [Middleware Ordering](#middleware-ordering)
3. [Session Management](#session-management)
4. [Permission System](#permission-system)
5. [Type-Safe Permissions](#type-safe-permissions)
6. [Helper Functions](#helper-functions)
7. [Best Practices](#best-practices)
8. [Troubleshooting](#troubleshooting)

---

## Architecture Overview

### Components

```
┌─────────────────────────────────────────────────────────────┐
│                    HTTP Request                              │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│              AuthMiddleware                                  │
│  - Extracts session_id from cookie                          │
│  - Loads user, orgs, and permissions from DB (batch)        │
│  - Stores Arc<Identity> in request extensions               │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│          OrgContextMiddleware (optional)                     │
│  - Extracts org_id from path/query/headers                  │
│  - Stores OrganizationId in request extensions              │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│          PermissionGuard (optional)                          │
│  - Checks if Identity has required PermissionKey            │
│  - Returns 403 Forbidden if permission missing              │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                  Handler Function                            │
│  - Access Identity via helpers or extensions                │
│  - Perform business logic                                   │
└─────────────────────────────────────────────────────────────┘
```

---

## Middleware Ordering

### Critical: Middleware Order Matters!

Middleware is applied in **reverse order** of how it's wrapped. The **last** `.wrap()` call executes **first**.

### Correct Order

```rust
HttpServer::new(move || {
    App::new()
        // 1. Infrastructure middleware (first to execute)
        .wrap(RequestIdMiddleware)
        .wrap(LoggingMiddleware)
        .wrap(SecurityHeadersMiddleware)
        
        // 2. Authentication (must run before permission checks)
        .wrap(AuthMiddleware::new(pool.clone()))
        
        // 3. Routes with permission guards
        .service(
            web::scope("/api/assets")
                // OrgContext extracts org_id from path/query
                .wrap(OrgContextMiddleware)
                // PermissionGuard checks cached permissions
                .wrap(PermissionGuard::new(PermissionKey::AssetsRead))
                .route("/list", web::get().to(list_assets))
        )
})
```

### Execution Flow

1. **RequestIdMiddleware** → Generates unique request ID
2. **LoggingMiddleware** → Logs request start
3. **SecurityHeadersMiddleware** → Adds security headers
4. **AuthMiddleware** → Loads Identity into extensions
5. **OrgContextMiddleware** → Extracts org_id
6. **PermissionGuard** → Validates permission
7. **Handler** → Business logic

### ⚠️ Common Mistakes

**DON'T** wrap PermissionGuard before AuthMiddleware:
```rust
// ❌ WRONG - PermissionGuard runs before AuthMiddleware
.wrap(AuthMiddleware::new(pool.clone()))
.wrap(PermissionGuard::new(PermissionKey::AssetsRead))
```

**DO** wrap in correct order:
```rust
// ✅ CORRECT - AuthMiddleware runs first
.wrap(PermissionGuard::new(PermissionKey::AssetsRead))
.wrap(AuthMiddleware::new(pool.clone()))
```

---

## Session Management

### Session Configuration

**File**: [`auth/middleware.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/auth/middleware.rs)

```rust
const SESSION_COOKIE_NAME: &str = "session_id";
const SESSION_EXPIRY_DAYS: i64 = 30;
```

### Session Lifecycle

1. **Login** (`POST /auth/login`)
   - Validates phone + OTP
   - Creates session in database
   - Sets `session_id` cookie (HttpOnly, Secure, SameSite=Strict)
   - Expires in 30 days

2. **Request Authentication**
   - AuthMiddleware extracts `session_id` from cookie
   - Validates session hasn't expired
   - Loads user data and permissions (batch query)
   - Stores `Arc<Identity>` in request extensions

3. **Logout** (`POST /auth/logout`)
   - Deletes session from database
   - Clears `session_id` cookie

### Session Expiry Behavior

- **Database**: Sessions have `expires_at` timestamp
- **Cookie**: Browser-side expiry matches database expiry
- **Validation**: Every request checks if session is expired
- **Cleanup**: Expired sessions should be periodically cleaned (TODO: implement cron job)

### Session Security

- **HttpOnly**: Cookie not accessible via JavaScript (XSS protection)
- **Secure**: Cookie only sent over HTTPS in production
- **SameSite=Strict**: Cookie not sent on cross-site requests (CSRF protection)
- **Expiry**: 30-day rolling expiry (TODO: implement session refresh)

---

## Permission System

### Permission Model

```
User ──┬──> Organization 1 ──┬──> Role A ──> Permissions [assets:read, assets:write]
       │                      └──> Role B ──> Permissions [users:read]
       │
       └──> Organization 2 ──┬──> Role C ──> Permissions [assets:read]
                             └──> Role D ──> Permissions [orgs:admin]
```

### Permission Caching

**File**: [`auth/middleware.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/auth/middleware.rs)

```rust
// Batch query: Get all permissions across all orgs
let all_permissions = iam::repo::get_all_permissions_for_user(pool, user_id)
    .await
    .unwrap_or_default();

// Flatten all permissions into a single HashSet for O(1) lookup
let mut permissions = std::collections::HashSet::new();
for (_org_id, perms) in all_permissions {
    permissions.extend(perms);
}

Arc::new(Identity {
    user_id: session.user_id,
    phone: user.phone,
    orgs,
    permissions,  // Cached for entire session
})
```

### Cache Behavior

#### ✅ What's Cached
- All permissions across all organizations
- Flattened into single `HashSet<PermissionKey>`
- Stored in `Arc<Identity>` for cheap cloning

#### ⏱️ Cache Lifetime
- **Duration**: Entire request lifecycle
- **Refresh**: Every new request re-queries database
- **Staleness**: Permissions changes take effect on next request

#### ⚠️ Staleness Considerations

**Scenario**: Admin revokes user's permission

1. **Current Request**: User still has cached permission ✅
2. **Next Request**: Permission is re-queried, user loses access ❌

**Mitigation**:
- For critical operations, consider re-checking permissions
- Implement permission change notifications (TODO)
- Session expiry provides natural refresh boundary

#### 📊 Performance Impact

**Before** (N+1 queries):
```
1 query: Get user
N queries: Get permissions for each org (one at a time)
Total: 1 + N queries
```

**After** (batch query):
```
1 query: Get user
1 query: Get all orgs
1 query: Get all permissions (batch)
Total: 3 queries
```

**Savings**: For user in 5 orgs: 7 queries → 3 queries (57% reduction)

---

## Type-Safe Permissions

### PermissionKey Enum

**File**: [`iam/models.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/iam/models.rs)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PermissionKey {
    // Assets
    AssetsRead,
    AssetsWrite,
    AssetsDelete,
    
    // Users
    UsersRead,
    UsersWrite,
    UsersDelete,
    
    // ... 27 total variants
}
```

### Benefits

1. **Compile-Time Safety**: Impossible to use invalid permission keys
2. **IDE Support**: Autocomplete for all permission variants
3. **Refactoring**: Rename permission → compiler finds all usages
4. **Performance**: Enum is `Copy`, HashSet uses integer hashing
5. **Type Checking**: `PermissionGuard::new(PermissionKey::AssetsRead)` ✅

### String Conversion

```rust
// Parse from database string
let perm_key: PermissionKey = "assets:read".parse()?;

// Convert to string for API responses
let perm_str: String = PermissionKey::AssetsRead.to_string();
```

### Usage in Middleware

```rust
use crate::iam::models::PermissionKey;

.wrap(PermissionGuard::new(PermissionKey::AssetsWrite))
```

**Compile Error Example**:
```rust
// ❌ Compile error: no variant `AssetWrite` (typo)
.wrap(PermissionGuard::new(PermissionKey::AssetWrite))
```

---

## Helper Functions

**File**: [`auth/helpers.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/auth/helpers.rs)

### `get_identity()`

Extract authenticated user identity from request.

```rust
pub fn get_identity(req: &HttpRequest) -> Result<Arc<Identity>, AuthError>
```

**Usage**:
```rust
let identity = get_identity(&req)?;
println!("User ID: {}", identity.user_id);
```

**Returns**:
- `Ok(Arc<Identity>)` if user is authenticated
- `Err(AuthError::Unauthorized)` if not authenticated

---

### `get_org_context()`

Extract organization ID from request (set by OrgContextMiddleware).

```rust
pub fn get_org_context(req: &HttpRequest) -> Result<OrganizationId, AuthError>
```

**Usage**:
```rust
let org_id = get_org_context(&req)?;
```

**Requires**: `OrgContextMiddleware` must be applied to route

---

### `has_permission()`

Check if user has a specific permission (non-failing).

```rust
pub fn has_permission(req: &HttpRequest, permission: PermissionKey) -> bool
```

**Usage**:
```rust
if has_permission(&req, PermissionKey::AssetsWrite) {
    // User can write assets
}
```

**Returns**: `true` if permission exists, `false` otherwise

---

### `require_permission()`

Require a specific permission, return error if missing.

```rust
pub fn require_permission(req: &HttpRequest, permission: PermissionKey) -> Result<(), AuthError>
```

**Usage**:
```rust
require_permission(&req, PermissionKey::AssetsDelete)?;
// Proceed with deletion
```

**Returns**:
- `Ok(())` if permission exists
- `Err(AuthError::Forbidden)` if permission missing

---

## Best Practices

### 1. Use PermissionGuard for Route-Level Protection

```rust
// ✅ GOOD: Automatic enforcement
.service(
    web::scope("/api/assets")
        .wrap(PermissionGuard::new(PermissionKey::AssetsWrite))
        .route("/create", web::post().to(create_asset))
)
```

```rust
// ❌ BAD: Manual checks (easy to forget)
async fn create_asset(req: HttpRequest) -> Result<HttpResponse> {
    require_permission(&req, PermissionKey::AssetsWrite)?;
    // ...
}
```

### 2. Use Arc<Identity> for Efficient Cloning

```rust
// ✅ GOOD: Cheap Arc clone
let identity = req.extensions().get::<Arc<Identity>>().cloned()?;
pass_to_helper(identity.clone());  // Just increments ref count
```

```rust
// ❌ BAD: Expensive full clone
let identity = req.extensions().get::<Identity>().cloned()?;
pass_to_helper(identity.clone());  // Clones entire struct
```

### 3. Batch Permission Checks

```rust
// ✅ GOOD: Single HashSet lookup per permission
if identity.has_permission(PermissionKey::AssetsRead) 
    && identity.has_permission(PermissionKey::AssetsWrite) {
    // ...
}
```

### 4. Document Permission Requirements

```rust
/// Create a new asset
/// 
/// **Required Permission**: `PermissionKey::AssetsWrite`
/// **Required Context**: Organization ID in path
async fn create_asset(req: HttpRequest, body: Json<CreateAssetRequest>) -> Result<HttpResponse>
```

---

## Troubleshooting

### Issue: "Authentication required" error

**Cause**: `Arc<Identity>` not found in request extensions

**Solutions**:
1. Ensure `AuthMiddleware` is applied to route
2. Check middleware ordering (AuthMiddleware must run first)
3. Verify session cookie is being sent

---

### Issue: "Forbidden" error despite having permission

**Cause**: Permission cache is stale

**Solutions**:
1. Make new request (cache refreshes every request)
2. Check permission was granted in correct organization
3. Verify permission key spelling matches database

---

### Issue: Permissions not updating after role change

**Cause**: Permission cache lasts for request lifecycle

**Expected Behavior**: Changes take effect on next request

**Workaround**: Force session refresh by logging out and back in

---

### Issue: Performance degradation with many users

**Cause**: N+1 query problem (should be fixed with batch queries)

**Verification**:
```sql
-- Check query count per request
SELECT COUNT(*) FROM pg_stat_statements 
WHERE query LIKE '%permissions%';
```

**Expected**: 1 batch query per request, not N queries

---

## Future Improvements

### TODO: Session Refresh
- Implement rolling session expiry
- Extend session on each request
- Configurable session timeout

### TODO: Permission Change Notifications
- WebSocket notifications for permission changes
- Invalidate cached permissions on role updates
- Real-time permission revocation

### TODO: Session Cleanup
- Cron job to delete expired sessions
- Configurable retention period
- Metrics on session usage

### TODO: Extension Trait
- Implement `RequestAuthExt` trait
- Add `req.identity()` method
- Add `req.org_context()` method
- Cleaner API for handlers

---

## Related Documentation

- [IAM System](./IAM_SYSTEM.md) - Role and permission management
- [API Authentication](./API_AUTH.md) - API endpoint authentication
- [Security Best Practices](./SECURITY.md) - Security guidelines
