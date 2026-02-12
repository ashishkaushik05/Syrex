# Middleware Guide

## Overview

This guide covers all middleware in the Syrex backend, their purpose, configuration, and ordering requirements.

---

## Available Middleware

### 1. RequestIdMiddleware

**Purpose**: Generates unique request ID for tracing

**Location**: [`middleware/request_id.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/middleware/request_id.rs)

**Usage**:
```rust
.wrap(RequestIdMiddleware)
```

**Behavior**:
- Generates UUID for each request
- Adds `X-Request-ID` header to response
- Stores request ID in extensions for logging

---

### 2. LoggingMiddleware

**Purpose**: Logs request/response details

**Location**: [`middleware/logging.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/middleware/logging.rs)

**Usage**:
```rust
.wrap(LoggingMiddleware)
```

**Logs**:
- Request method, path, query params
- Response status code, duration
- Request ID for correlation

---

### 3. SecurityHeadersMiddleware

**Purpose**: Adds security headers to responses

**Location**: [`middleware/security_headers.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/middleware/security_headers.rs)

**Usage**:
```rust
.wrap(SecurityHeadersMiddleware)
```

**Headers Added**:
- `X-Content-Type-Options: nosniff`
- `X-Frame-Options: DENY`
- `X-XSS-Protection: 1; mode=block`
- `Strict-Transport-Security: max-age=31536000`

---

### 4. AuthMiddleware

**Purpose**: Authenticates requests and loads user identity

**Location**: [`auth/middleware.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/auth/middleware.rs)

**Usage**:
```rust
.wrap(AuthMiddleware::new(pool.clone()))
```

**Behavior**:
1. Extracts `session_id` from cookie
2. Validates session hasn't expired
3. Loads user, orgs, and permissions (batch query)
4. Stores `Arc<Identity>` in request extensions

**Configuration**:
```rust
const SESSION_COOKIE_NAME: &str = "session_id";
const SESSION_EXPIRY_DAYS: i64 = 30;
```

---

### 5. OrgContextMiddleware

**Purpose**: Extracts organization ID from request

**Location**: [`middleware/org_context.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/middleware/org_context.rs)

**Usage**:
```rust
.wrap(OrgContextMiddleware)
```

**Extraction Priority**:
1. Path parameter: `/api/orgs/{org_id}/...`
2. Query parameter: `?org_id=...`
3. Header: `X-Organization-ID: ...`

**Stores**: `OrganizationId` in request extensions

---

### 6. PermissionGuard

**Purpose**: Enforces permission requirements

**Location**: [`middleware/permission.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/middleware/permission.rs)

**Usage**:
```rust
use crate::iam::models::PermissionKey;

.wrap(PermissionGuard::new(PermissionKey::AssetsWrite))
```

**Behavior**:
1. Extracts `Arc<Identity>` from extensions
2. Checks if user has required permission (O(1) HashSet lookup)
3. Returns 403 Forbidden if permission missing

**Requires**: `AuthMiddleware` must run first

---

### 7. RateLimitMiddleware

**Purpose**: Rate limits requests per IP/user

**Location**: [`middleware/rate_limit.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/middleware/rate_limit.rs)

**Usage**:
```rust
.wrap(RateLimitMiddleware::new(100, Duration::from_secs(60)))
```

**Configuration**:
- `max_requests`: Maximum requests allowed
- `window`: Time window for rate limiting

---

### 8. TimeoutMiddleware

**Purpose**: Enforces request timeout

**Location**: [`middleware/timeout.rs`](file:///home/ashish/Documents/code/Syrex/backend/src/middleware/timeout.rs)

**Usage**:
```rust
.wrap(TimeoutMiddleware::new(Duration::from_secs(30)))
```

**Behavior**:
- Returns 504 Gateway Timeout if request exceeds duration
- Cancels ongoing request processing

---

## Middleware Ordering

### Critical Rule: Last Wrapped = First Executed

Middleware is applied in **reverse order** of wrapping.

### Recommended Order

```rust
HttpServer::new(move || {
    App::new()
        // Layer 1: Infrastructure (outermost, runs first)
        .wrap(RequestIdMiddleware)
        .wrap(LoggingMiddleware)
        .wrap(SecurityHeadersMiddleware)
        .wrap(TimeoutMiddleware::new(Duration::from_secs(30)))
        
        // Layer 2: Authentication (must run before permission checks)
        .wrap(AuthMiddleware::new(pool.clone()))
        
        // Layer 3: Rate limiting (after auth to identify users)
        .wrap(RateLimitMiddleware::new(100, Duration::from_secs(60)))
        
        // Layer 4: Routes with specific middleware
        .service(
            web::scope("/api/assets")
                // Route-specific middleware (innermost, runs last)
                .wrap(OrgContextMiddleware)
                .wrap(PermissionGuard::new(PermissionKey::AssetsRead))
                .route("/list", web::get().to(list_assets))
        )
})
```

### Execution Flow

```
Request
  ↓
RequestIdMiddleware (generate ID)
  ↓
LoggingMiddleware (log start)
  ↓
SecurityHeadersMiddleware (add headers)
  ↓
TimeoutMiddleware (start timer)
  ↓
AuthMiddleware (load identity)
  ↓
RateLimitMiddleware (check limits)
  ↓
OrgContextMiddleware (extract org_id)
  ↓
PermissionGuard (check permission)
  ↓
Handler (business logic)
  ↓
Response
```

---

## Common Patterns

### Pattern 1: Public Endpoint (No Auth)

```rust
.service(
    web::scope("/api/public")
        .route("/health", web::get().to(health_check))
)
```

**Middleware**: Only infrastructure middleware (RequestId, Logging, Security)

---

### Pattern 2: Authenticated Endpoint (No Permission Check)

```rust
.service(
    web::scope("/api/profile")
        .wrap(AuthMiddleware::new(pool.clone()))
        .route("/me", web::get().to(get_profile))
)
```

**Middleware**: Infrastructure + Auth

---

### Pattern 3: Permission-Protected Endpoint

```rust
.service(
    web::scope("/api/assets")
        .wrap(PermissionGuard::new(PermissionKey::AssetsWrite))
        .wrap(AuthMiddleware::new(pool.clone()))
        .route("/create", web::post().to(create_asset))
)
```

**Middleware**: Infrastructure + Auth + Permission

---

### Pattern 4: Organization-Scoped Endpoint

```rust
.service(
    web::scope("/api/orgs/{org_id}/assets")
        .wrap(PermissionGuard::new(PermissionKey::AssetsRead))
        .wrap(OrgContextMiddleware)
        .wrap(AuthMiddleware::new(pool.clone()))
        .route("/list", web::get().to(list_org_assets))
)
```

**Middleware**: Infrastructure + Auth + OrgContext + Permission

---

## Troubleshooting

### Issue: Middleware not executing

**Cause**: Middleware wrapped in wrong order

**Solution**: Remember last wrapped = first executed

---

### Issue: Permission check fails despite auth

**Cause**: PermissionGuard wrapped before AuthMiddleware

**Solution**: Wrap AuthMiddleware last (so it runs first)

---

### Issue: Org context not available

**Cause**: OrgContextMiddleware not applied to route

**Solution**: Add `.wrap(OrgContextMiddleware)` to route

---

## Performance Considerations

### Middleware Overhead

Each middleware adds latency:
- RequestId: ~0.1ms (UUID generation)
- Logging: ~0.5ms (I/O)
- Auth: ~5-10ms (database query)
- Permission: ~0.1ms (HashSet lookup)

**Total**: ~6-11ms overhead per request

### Optimization Tips

1. **Cache Auth**: Use session-based auth (already implemented)
2. **Batch Queries**: Load all permissions at once (already implemented)
3. **Skip Auth**: Use public endpoints for health checks
4. **Connection Pooling**: Reuse database connections

---

## Related Documentation

- [Authentication System](./AUTH_SYSTEM.md)
- [Permission System](./PERMISSIONS.md)
- [API Security](./SECURITY.md)
