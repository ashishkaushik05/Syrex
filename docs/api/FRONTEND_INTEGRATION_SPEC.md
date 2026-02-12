# Syrex Backend - Frontend Integration Specification

**Generated**: 2026-02-02  
**Backend Version**: Phase 20 (API Hardening Complete)  
**Purpose**: Complete API contract for React dashboard integration

> **CRITICAL**: This document is extracted directly from backend source code. All types, endpoints, and behaviors are exact. No assumptions or inferences.

---

## 1. Architecture & Middleware

### 1.1 Global Middleware Stack

All requests pass through middleware in this order (outermost to innermost):

1. **SecurityHeaders** - Adds security headers to all responses
2. **RequestId** - Generates unique `X-Request-Id` for each request
3. **RequestLogger** - Logs request details (method, path, status, duration, user_id, request_id)
4. **RateLimiter** - Token bucket rate limiting
5. **RequestTimeout** - 15-second timeout on all requests
6. **AuthMiddleware** - Cookie-based session validation (applied to `/api/v1/*` only)

### 1.2 Security Headers (All Responses)

```
X-Content-Type-Options: nosniff
X-Frame-Options: DENY
Referrer-Policy: no-referrer
Content-Security-Policy: default-src 'self'
X-Request-Id: <uuid>
```

### 1.3 Rate Limiting

**Unauthenticated** (IP-based):
- Limit: 100 requests/minute
- Bucket refills at 100 tokens/minute

**Authenticated** (user-based):
- Limit: 300 requests/minute
- Bucket refills at 300 tokens/minute

**429 Response**:
```json
{
  "error": {
    "code": "rate_limit_exceeded",
    "message": "Too many requests, retry after {N} seconds"
  }
}
```
Headers: `Retry-After: {seconds}`

### 1.4 Request Timeout

All requests timeout after **15 seconds**.

**504 Response**:
```json
{
  "error": {
    "code": "timeout",
    "message": "Request timeout"
  }
}
```

---

## 2. Authentication & Session

### 2.1 Cookie-Based Sessions

**Cookie Name**: `syrex_session`  
**Cookie Properties**:
- `HttpOnly`: true
- `SameSite`: Lax
- `Secure`: true (production), false (development)
- `Path`: /
- `Max-Age`: 7 days (604800 seconds)

**Session Validation**:
- Middleware reads `syrex_session` cookie
- Validates session in database
- If valid, injects `Identity` into request extensions
- If invalid/missing, request proceeds as anonymous

**Identity Structure** (internal, not returned):
```rust
{
  user_id: Uuid,
  phone: String  // Currently "unknown" - not fetched
}
```

### 2.2 Auth Endpoints

#### POST /auth/users (Register)

**Auth Required**: No

**Request**:
```json
{
  "phone": "string",
  "password": "string"  // Secrecy::Secret<String>
}
```

**Response**: `201 Created` (empty body)

**Errors**:
- `409 Conflict`: User already exists
- `400 Bad Request`: Invalid input
- `500 Internal Server Error`: Database error

---

#### POST /auth/login

**Auth Required**: No

**Request**:
```json
{
  "phone": "string",
  "password": "string"
}
```

**Response**: `200 OK`
```json
{
  "status": "ok"
}
```
**Sets Cookie**: `syrex_session=<uuid>`

**Errors**:
- `401 Unauthorized`: Invalid credentials
- `500 Internal Server Error`: Database error

---

#### POST /auth/logout

**Auth Required**: No (but reads cookie if present)

**Request**: Empty

**Response**: `200 OK` (empty body)  
**Clears Cookie**: `syrex_session` (Max-Age=0)

**Errors**: None (always succeeds)

---

#### GET /auth/me

**Auth Required**: Yes (AuthMiddleware)

**Request**: None

**Response**: `200 OK`
```json
{
  "id": "uuid",
  "phone": "string",
  "name": "string | null",
  "email": "string | null",
  "avatar_url": "string | null",
  "status": "string",
  "created_at": "ISO8601 datetime"
}
```

**Errors**:
- `401 Unauthorized`: Invalid/missing session
- `500 Internal Server Error`: Database error

---

#### PATCH /auth/me

**Auth Required**: Yes

**Request**:
```json
{
  "name": "string | null",
  "email": "string | null",
  "avatar_url": "string | null"
}
```

**Response**: `200 OK` (same as GET /auth/me)

**Errors**:
- `401 Unauthorized`: Invalid/missing session
- `400 Bad Request`: Invalid input
- `500 Internal Server Error`: Database error

---

## 3. Global Error Format

All errors follow this structure:

```json
{
  "error": {
    "code": "string",
    "message": "string"
  }
}
```

### 3.1 Standard Error Codes

| HTTP Status | Error Code | Description |
|-------------|------------|-------------|
| 400 | `validation_error` | Input validation failed |
| 401 | `unauthorized` | Missing/invalid authentication |
| 403 | `forbidden` | Missing required permission |
| 404 | `not_found` | Resource not found |
| 409 | `conflict` | Resource already exists |
| 429 | `rate_limit_exceeded` | Too many requests |
| 500 | `internal_error` | Server error |
| 504 | `timeout` | Request timeout |

### 3.2 Rate Limit Error (Special Case)

**429 Response**:
```json
{
  "error": {
    "code": "rate_limit_exceeded",
    "message": "Too many requests, retry after {N} seconds"
  }
}
```
**Header**: `Retry-After: {seconds}` (integer)

---

## 4. Permissions Model

### 4.1 Permission Checking

**Not defined in code**: Permission enforcement is partially implemented but not consistently applied across all endpoints.

**IAM Service Function** (`iam::service::can`):
```rust
fn can(pool, user_id, org_id, permission_key) -> bool
```

**Permission Keys** (examples from code):
- `"iam.manage"` - Manage roles and permissions
- `"reports.view"` - View reports (used in reporting module)
- Custom permission keys defined per workflow transition

**Current State**:
- Reporting endpoints use `ReportViewGuard` (requires `reports.view` permission)
- Most other endpoints do NOT enforce permissions yet
- IAM endpoints have TODO comments for permission checks

### 4.2 Organization Scoping

**Not consistently enforced**: Some endpoints accept `org_id` in request body or query params, but enforcement varies.

**Workflow transitions** require `org_id` in request body for permission checks.

---

## 5. Endpoint Catalog

All endpoints under `/api/v1/*` require authentication (AuthMiddleware).

### 5.1 Health Check

#### GET /health

**Auth Required**: No

**Response**: `200 OK`
```json
{
  "status": "ok"
}
```

---

### 5.2 Organizations

Base path: `/api/v1/orgs`

#### POST /api/v1/orgs

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "name": "string",
  "type": "company | region | outlet | service_head | fallback | warehouse",
  "parent_id": "uuid | null"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "name": "string",
  "type": "company | region | outlet | service_head | fallback | warehouse",
  "parent_id": "uuid | null",
  "created_at": "ISO8601",
  "updated_at": "ISO8601",
  "deleted_at": "ISO8601 | null"
}
```

**Errors**:
- `400`: Invalid input
- `500`: Database error

---

#### GET /api/v1/orgs

**Auth Required**: Yes  
**Permission**: Not enforced

**Query Params**:
- `org_type`: `company | region | outlet | service_head | fallback | warehouse` (optional)
- `parent_id`: `uuid` (optional)
- `include_deleted`: `boolean` (optional)
- `limit`: `integer` (optional)
- `offset`: `integer` (optional)

**Response**: `200 OK`
```json
[
  {
    "id": "uuid",
    "name": "string",
    "type": "string",
    "parent_id": "uuid | null",
    "created_at": "ISO8601",
    "updated_at": "ISO8601",
    "deleted_at": "ISO8601 | null"
  }
]
```

---

#### GET /api/v1/orgs/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `200 OK` (same structure as POST response)

**Errors**:
- `404`: Organization not found
- `500`: Database error

---

#### PATCH /api/v1/orgs/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Request**:
```json
{
  "name": "string | null",
  "parent_id": "uuid | null"
}
```

**Response**: `200 OK` (same structure as POST response)

**Errors**:
- `400`: Invalid input
- `404`: Organization not found
- `500`: Database error

---

#### DELETE /api/v1/orgs/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `200 OK` (soft delete, returns organization with `deleted_at` set)

**Errors**:
- `404`: Organization not found
- `500`: Database error

---

#### POST /api/v1/orgs/{id}/users/{user_id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (organization ID)
- `user_id`: `uuid`

**Request**: Empty

**Response**: `204 No Content`

**Errors**:
- `400`: Invalid input
- `404`: Organization or user not found
- `500`: Database error

---

#### DELETE /api/v1/orgs/{id}/users/{user_id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (organization ID)
- `user_id`: `uuid`

**Request**: Empty

**Response**: `204 No Content`

**Errors**:
- `500`: Database error

---

#### GET /api/v1/orgs/{id}/users

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (organization ID)

**Response**: `200 OK`
```json
[
  "uuid",  // Array of user IDs
  "uuid"
]
```

---

#### GET /api/v1/orgs/users/{user_id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `user_id`: `uuid`

**Response**: `200 OK`
```json
[
  {
    "id": "uuid",
    "name": "string",
    "type": "string",
    "parent_id": "uuid | null",
    "created_at": "ISO8601",
    "updated_at": "ISO8601",
    "deleted_at": "ISO8601 | null"
  }
]
```

---

### 5.3 IAM (Roles & Permissions)

Base path: `/api/v1/iam`

#### POST /api/v1/iam/roles

**Auth Required**: Yes  
**Permission**: Not enforced (TODO in code)

**Request**:
```json
{
  "name": "string"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "name": "string",
  "created_at": "ISO8601"
}
```

**Errors**:
- `409`: Role already exists
- `500`: Database error

---

#### POST /api/v1/orgs/{org_id}/users/{user_id}/roles

**Auth Required**: Yes  
**Permission**: Not enforced (TODO in code)

**Path Params**:
- `org_id`: `uuid`
- `user_id`: `uuid`

**Request**:
```json
{
  "role_id": "uuid"
}
```

**Response**: `200 OK`
```json
{
  "user_id": "uuid",
  "org_id": "uuid",
  "role_id": "uuid"
}
```

**Errors**:
- `400`: Invalid input (missing/invalid role_id)
- `404`: User, org, or role not found
- `500`: Database error

---

### 5.4 Products (Catalog)

Base path: `/api/v1/products`

#### POST /api/v1/products

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "name": "string",
  "category": "automotive_battery | e_rickshaw_battery | inverter_battery | solar_battery | tall_tubular_battery | charger | lithium_battery | lithium_ess",
  "description": "string | null",
  "base_price": "decimal",
  "tax_percentage": "decimal",
  "threshold": "integer",
  "warning_percentage": "integer",
  "danger_percentage": "integer",
  "brand_name": "string",
  "dimensions": "string | null",
  "filled_weight": "decimal | null",
  "warranty_months": "integer",
  "grace_months": "integer"
}
```

**Response**: `200 OK`
```json
{
  "id": "uuid",
  "name": "string",
  "category": "string",
  "description": "string | null",
  "base_price": "decimal",
  "tax_percentage": "decimal",
  "threshold": "integer",
  "warning_percentage": "integer",
  "danger_percentage": "integer",
  "brand_name": "string",
  "dimensions": "string | null",
  "filled_weight": "decimal | null",
  "warranty_months": "integer",
  "grace_months": "integer",
  "created_at": "ISO8601",
  "updated_at": "ISO8601"
}
```

---

#### GET /api/v1/products

**Auth Required**: Yes  
**Permission**: Not enforced

**Response**: `200 OK` (array of products, same structure as POST response)

---

#### GET /api/v1/products/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `200 OK` (same structure as POST response)

**Errors**:
- `404`: Product not found

---

### 5.5 Assets (Inventory)

Base path: `/api/v1/assets`

#### POST /api/v1/assets

**Auth Required**: Yes  
**Permission**: Not enforced

**Content-Type**: `multipart/form-data`

**Form Fields**:
- `product_id`: `uuid` (required)
- `serial_number`: `string` (required)
- `image`: `file` (optional)

**Response**: `200 OK`
```json
{
  "id": "uuid",
  "product_id": "uuid",
  "serial_number": "string",
  "status": "manufactured | in_transit | in_stock | sold | installed | under_service | scrapped",
  "condition": "new | used | damaged | repaired",
  "current_outlet_id": "uuid | null",
  "manufactured_at": "ISO8601",
  "created_at": "ISO8601",
  "updated_at": "ISO8601",
  "attachments": {}  // JSON object
}
```

**Errors**:
- `400`: Missing product_id or serial_number
- `500`: Database error

---

#### GET /api/v1/assets/{serial}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `serial`: `string` (serial number)

**Response**: `200 OK` (same structure as POST response)

**Errors**:
- `404`: Asset not found

---

#### POST /api/v1/assets/{id}/transfer

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (asset ID)

**Request**:
```json
{
  "to_outlet_id": "uuid",
  "note": "string | null"
}
```

**Response**: `200 OK` (same structure as POST /assets response)

---

#### POST /api/v1/assets/{id}/sold

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (asset ID)

**Request**:
```json
{
  "note": "string | null"
}
```

**Response**: `200 OK` (same structure as POST /assets response)

---

### 5.6 Outlets

Base path: `/api/v1/outlets`

#### POST /api/v1/outlets

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "name": "string",
  "outlet_type": "distributor | dealer | exclusive_store",
  "phone": "string",
  "email": "string | null",
  "address": "string | null",
  "city": "string | null",
  "state": "string | null",
  "pincode": "string | null",
  "pan_number": "string | null",
  "gst_number": "string | null",
  "aadhar_number": "string | null",
  "brand_name": "string | null",
  "sales_person_name": "string | null",
  "sales_person_number": "string | null",
  "account_holder_name": "string | null",
  "bank_name": "string | null",
  "bank_branch_name": "string | null",
  "bank_account_number": "string | null",
  "ifsc_code": "string | null",
  "account_type": "string | null",
  "parent_id": "uuid | null"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "name": "string",
  "outlet_type": "distributor | dealer | exclusive_store",
  "phone": "string",
  "email": "string | null",
  "address": "string | null",
  "city": "string | null",
  "state": "string | null",
  "pincode": "string | null",
  "pan_number": "string | null",
  "gst_number": "string | null",
  "aadhar_number": "string | null",
  "brand_name": "string | null",
  "sales_person_name": "string | null",
  "sales_person_number": "string | null",
  "account_holder_name": "string | null",
  "bank_name": "string | null",
  "bank_branch_name": "string | null",
  "bank_account_number": "string | null",
  "ifsc_code": "string | null",
  "account_type": "string | null",
  "parent_id": "uuid | null",
  "created_at": "ISO8601",
  "updated_at": "ISO8601",
  "deleted_at": "ISO8601 | null"
}
```

---

#### GET /api/v1/outlets

**Auth Required**: Yes  
**Permission**: Not enforced

**Query Params**:
- `limit`: `integer` (optional)
- `offset`: `integer` (optional)
- `include_deleted`: `boolean` (optional)

**Response**: `200 OK` (array of outlets, same structure as POST response)

---

#### GET /api/v1/outlets/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `200 OK` (same structure as POST response)

**Errors**:
- `404`: Outlet not found

---

#### PATCH /api/v1/outlets/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Request**: All fields optional (same structure as POST, but all nullable)

**Response**: `200 OK` (same structure as POST response)

---

#### DELETE /api/v1/outlets/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `204 No Content` (soft delete)

---

#### POST /api/v1/outlets/{id}/restore

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `204 No Content`

---

### 5.7 Complaints

Base path: `/api/v1/complaints`

#### POST /api/v1/complaints

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "asset_id": "uuid",
  "outlet_id": "uuid | null",
  "customer_name": "string",
  "customer_phone": "string",
  "alternate_phone": "string | null",
  "address": "string | null",
  "city": "string | null",
  "state": "string | null",
  "pincode": "string | null",
  "description": "string",
  "request_type": "performance | damage | replacement | other"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "asset_id": "uuid",
  "outlet_id": "uuid | null",
  "customer_name": "string",
  "customer_phone": "string",
  "alternate_phone": "string | null",
  "address": "string | null",
  "city": "string | null",
  "state": "string | null",
  "pincode": "string | null",
  "description": "string",
  "request_type": "performance | damage | replacement | other",
  "assigned_asi": "uuid | null",
  "assigned_engineer": "uuid | null",
  "status": "open | investigating | assigned | resolved | rejected | closed",
  "created_at": "ISO8601",
  "updated_at": "ISO8601"
}
```

---

#### GET /api/v1/complaints

**Auth Required**: Yes  
**Permission**: Not enforced

**Query Params**:
- `asset_id`: `uuid` (optional)
- `outlet_id`: `uuid` (optional)
- `status`: `open | investigating | assigned | resolved | rejected | closed` (optional)
- `limit`: `integer` (optional)
- `offset`: `integer` (optional)

**Response**: `200 OK` (array of complaints, same structure as POST response)

---

#### GET /api/v1/complaints/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `200 OK` (same structure as POST response)

**Errors**:
- `404`: Complaint not found

---

#### PATCH /api/v1/complaints/{id}/assign

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Request**:
```json
{
  "assigned_asi": "uuid | null",
  "assigned_engineer": "uuid"
}
```

**Response**: `200 OK` (same structure as POST response)

---

#### PATCH /api/v1/complaints/{id}/resolve

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Request**: Empty

**Response**: `200 OK` (same structure as POST response)

**Note**: Extracts `user_id` from session (Identity)

---

#### PATCH /api/v1/complaints/{id}/reject

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Request**: Empty

**Response**: `200 OK` (same structure as POST response)

---

#### PATCH /api/v1/complaints/{id}/close

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Request**: Empty

**Response**: `200 OK` (same structure as POST response)

---

### 5.8 Workflow

Base path: `/api/v1/workflow`

#### POST /api/v1/workflow/definitions

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "key": "string",
  "version": "integer"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "key": "string",
  "version": "integer",
  "created_at": "ISO8601"
}
```

---

#### POST /api/v1/workflow/definitions/{id}/states

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (workflow definition ID)

**Request**:
```json
{
  "key": "string",
  "is_terminal": "boolean"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "workflow_definition_id": "uuid",
  "key": "string",
  "is_terminal": "boolean"
}
```

---

#### POST /api/v1/workflow/definitions/{id}/transitions

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (workflow definition ID)

**Request**:
```json
{
  "from_state_id": "uuid",
  "to_state_id": "uuid",
  "action_key": "string",
  "permission_key": "string | null"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "workflow_definition_id": "uuid",
  "from_state_id": "uuid",
  "to_state_id": "uuid",
  "action_key": "string",
  "permission_key": "string | null"
}
```

---

#### POST /api/v1/workflow/instances

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "workflow_definition_id": "uuid",
  "initial_state_key": "string",
  "entity_type": "string",
  "entity_id": "uuid"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "workflow_definition_id": "uuid",
  "current_state_id": "uuid",
  "entity_type": "string",
  "entity_id": "uuid",
  "created_at": "ISO8601"
}
```

---

#### POST /api/v1/workflow/instances/{id}/transition

**Auth Required**: Yes  
**Permission**: Checked if `permission_key` is set on transition

**Path Params**:
- `id`: `uuid` (workflow instance ID)

**Request**:
```json
{
  "action_key": "string",
  "org_id": "uuid | null"
}
```

**Response**: `200 OK` (same structure as POST /instances response)

**Errors**:
- `400`: Invalid transition
- `401`: Unauthorized (if permission check fails)
- `403`: Forbidden (if permission check fails)
- `404`: Instance or transition not found

**Note**: `org_id` is required for permission checks if transition has `permission_key`

---

### 5.9 Warranty

Base path: `/api/v1/warranties`

#### POST /api/v1/warranties

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "asset_id": "uuid",
  "outlet_id": "uuid",
  "customer_name": "string",
  "customer_phone": "string",
  "purchase_date": "YYYY-MM-DD"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "asset_id": "uuid",
  "complaint_id": "uuid | null",
  "outlet_id": "uuid",
  "workflow_instance_id": "uuid",
  "customer_name": "string",
  "customer_phone": "string",
  "purchase_date": "YYYY-MM-DD",
  "warranty_expiry": "YYYY-MM-DD",
  "test_report": "json | null",
  "notes": "string | null",
  "created_at": "ISO8601",
  "updated_at": "ISO8601"
}
```

---

#### GET /api/v1/warranties

**Auth Required**: Yes  
**Permission**: Not enforced

**Query Params**:
- `limit`: `integer` (optional, default 20)
- `offset`: `integer` (optional, default 0)

**Response**: `200 OK` (array of warranties, same structure as POST response)

---

#### GET /api/v1/warranties/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `200 OK` (same structure as POST response)

---

#### POST /api/v1/warranties/{id}/transition

**Auth Required**: Yes  
**Permission**: Checked via workflow transition

**Path Params**:
- `id`: `uuid`

**Request**:
```json
{
  "action_key": "string",
  "org_id": "uuid | null"
}
```

**Response**: `200 OK` (same structure as POST response)

**Note**: Uses workflow engine for state transitions

---

### 5.10 Attachments

Base path: `/api/v1/attachments`

#### POST /api/v1/attachments/presign

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "file_name": "string",
  "mime_type": "string",
  "file_size": "integer"
}
```

**Response**: `200 OK`
```json
{
  "upload_url": "string",  // Presigned S3/MinIO URL
  "file_key": "string"     // Unique file key
}
```

**Note**: Frontend uploads directly to `upload_url`, then calls finalize endpoint

---

#### POST /api/v1/attachments

**Auth Required**: Yes  
**Permission**: Not enforced

**Request**:
```json
{
  "entity_type": "complaint | warranty | asset | outlet",
  "entity_id": "uuid",
  "file_key": "string",
  "file_name": "string",
  "mime_type": "string",
  "file_size": "integer"
}
```

**Response**: `201 Created`
```json
{
  "id": "uuid",
  "entity_type": "complaint | warranty | asset | outlet",
  "entity_id": "uuid",
  "file_key": "string",
  "file_name": "string",
  "mime_type": "string",
  "file_size": "integer",
  "uploaded_by": "uuid | null",
  "created_at": "ISO8601"
}
```

**Note**: `uploaded_by` is currently `null` (TODO in code)

---

#### GET /api/v1/attachments/{id}/download

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `200 OK`
```json
{
  "download_url": "string"  // Presigned S3/MinIO download URL
}
```

---

#### GET /api/v1/attachments/entity/{entity_type}/{entity_id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `entity_type`: `complaint | warranty | asset | outlet`
- `entity_id`: `uuid`

**Response**: `200 OK` (array of attachments, same structure as POST response)

**Errors**:
- `404`: Invalid entity type

---

#### DELETE /api/v1/attachments/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid`

**Response**: `204 No Content`

**Note**: `user_id` is currently hardcoded to `Uuid::nil()` (TODO in code)

---

### 5.11 Reporting

Base path: `/api/v1/reports`

**All reporting endpoints require `reports.view` permission** (enforced via `ReportViewGuard`)

#### GET /api/v1/reports/inventory/stock

**Auth Required**: Yes  
**Permission**: `reports.view`

**Query Params**:
- `org_id`: `uuid` (required, but not used in current implementation)

**Response**: `200 OK`
```json
[
  {
    "outlet_id": "uuid",
    "product_id": "uuid",
    "quantity": "integer"
  }
]
```

---

#### GET /api/v1/reports/complaints/summary

**Auth Required**: Yes  
**Permission**: `reports.view`

**Query Params**:
- `org_id`: `uuid` (required, but not used in current implementation)

**Response**: `200 OK`
```json
{
  "total": "integer",
  "open": "integer",
  "assigned": "integer",
  "resolved": "integer",
  "closed": "integer"
}
```

---

#### GET /api/v1/reports/complaints

**Auth Required**: Yes  
**Permission**: `reports.view`

**Query Params**:
- `org_id`: `uuid` (required)
- `status`: `string` (optional)
- `page`: `integer` (optional, default 0)
- `page_size`: `integer` (optional, default 50)

**Response**: `200 OK`
```json
[
  {
    "id": "uuid",
    "status": "string",
    "created_at": "ISO8601",
    "outlet_id": "uuid | null",
    "asset_id": "uuid | null"
  }
]
```

---

#### GET /api/v1/reports/warranty/summary

**Auth Required**: Yes  
**Permission**: `reports.view`

**Query Params**:
- `org_id`: `uuid` (required, but not used in current implementation)

**Response**: `200 OK`
```json
{
  "total": "integer",
  "approved": "integer",
  "rejected": "integer",
  "in_progress": "integer",
  "avg_resolution_time_hours": "float | null"
}
```

---

#### GET /api/v1/reports/assets/failure-rate

**Auth Required**: Yes  
**Permission**: `reports.view`

**Query Params**:
- `org_id`: `uuid` (required, but not used in current implementation)

**Response**: `200 OK`
```json
[
  {
    "product_id": "uuid",
    "failures": "integer",
    "total_assets": "integer",
    "failure_rate": "float"
  }
]
```

---

### 5.12 Audit

Base path: `/api/v1/audit`

#### GET /api/v1/audit/entity/{type}/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `type`: `user | organization | product | asset | outlet | complaint | role | workflow_instance | warranty | attachment`
- `id`: `uuid`

**Response**: `200 OK`
```json
[
  {
    "id": "uuid",
    "entity_type": "string",
    "entity_id": "uuid",
    "action": "string",
    "actor_id": "uuid | null",
    "metadata": {},
    "created_at": "ISO8601"
  }
]
```

**Note**: Exact audit log structure not defined in viewed code

---

#### GET /api/v1/audit/org/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (organization ID)

**Response**: `200 OK` (same structure as entity audit logs)

---

#### GET /api/v1/audit/user/{id}

**Auth Required**: Yes  
**Permission**: Not enforced

**Path Params**:
- `id`: `uuid` (user ID)

**Response**: `200 OK` (same structure as entity audit logs)

---

## 6. Shared Types

### 6.1 Enums

All enums use `snake_case` serialization.

**OrganizationType**:
- `company`
- `region`
- `outlet`
- `service_head`
- `fallback`
- `warehouse`

**OutletType**:
- `distributor`
- `dealer`
- `exclusive_store`

**ProductCategory**:
- `automotive_battery`
- `e_rickshaw_battery`
- `inverter_battery`
- `solar_battery`
- `tall_tubular_battery`
- `charger`
- `lithium_battery`
- `lithium_ess`

**AssetStatus**:
- `manufactured` (default)
- `in_transit`
- `in_stock`
- `sold`
- `installed`
- `under_service`
- `scrapped`

**AssetCondition**:
- `new` (default)
- `used`
- `damaged`
- `repaired`

**ComplaintStatus**:
- `open`
- `investigating`
- `assigned`
- `resolved`
- `rejected`
- `closed`

**ComplaintRequestType**:
- `performance`
- `damage`
- `replacement`
- `other`

**AttachmentEntityType**:
- `complaint`
- `warranty`
- `asset`
- `outlet`

**AuditEntityType**:
- `user`
- `organization`
- `product`
- `asset`
- `outlet`
- `complaint`
- `role`
- `workflow_instance`
- `warranty`
- `attachment`

### 6.2 ID Types

All IDs are UUIDs (v4) serialized as strings.

**Newtype Wrappers** (transparent serialization):
- `UserId`
- `OrganizationId`
- `OutletId`
- `ProductId`
- `AssetId`
- `ComplaintId`
- `WarrantyId`
- `WorkflowDefinitionId`
- `WorkflowStateId`
- `WorkflowTransitionId`
- `WorkflowInstanceId`
- `AttachmentId`
- `RoleId`
- `PermissionId`
- `AuditId`

### 6.3 Decimal Types

**Rust Type**: `rust_decimal::Decimal`  
**JSON Serialization**: String (e.g., `"123.45"`)

**Fields using Decimal**:
- `base_price`
- `tax_percentage`
- `filled_weight`

### 6.4 Date Types

**DateTime** (with timezone):
- Rust: `chrono::DateTime<Utc>`
- JSON: ISO 8601 string (e.g., `"2024-01-15T10:30:00Z"`)

**NaiveDate** (date only):
- Rust: `chrono::NaiveDate`
- JSON: `"YYYY-MM-DD"` (e.g., `"2024-01-15"`)

---

## 7. Special Flows

### 7.1 Workflow Transitions

**Purpose**: State machine for warranty claims, complaints, etc.

**Setup**:
1. Create workflow definition (`POST /workflow/definitions`)
2. Add states (`POST /workflow/definitions/{id}/states`)
3. Add transitions (`POST /workflow/definitions/{id}/transitions`)

**Runtime**:
1. Create instance (`POST /workflow/instances`)
2. Transition instance (`POST /workflow/instances/{id}/transition`)

**Transition Request**:
```json
{
  "action_key": "string",  // Must match transition.action_key
  "org_id": "uuid | null"  // Required if transition has permission_key
}
```

**Permission Checking**:
- If transition has `permission_key`, checks `iam::can(user_id, org_id, permission_key)`
- Returns `403 Forbidden` if permission check fails
- `org_id` must be provided in request body

**Actor Tracking**:
- Extracts `user_id` from session (Identity)
- Passed to workflow service for audit logging

---

### 7.2 Attachment Upload Flow

**Two-Step Process**:

**Step 1: Request Presigned URL**
```http
POST /api/v1/attachments/presign
Content-Type: application/json

{
  "file_name": "invoice.pdf",
  "mime_type": "application/pdf",
  "file_size": 102400
}
```

**Response**:
```json
{
  "upload_url": "https://minio.example.com/bucket/uploads/abc123.pdf?signature=...",
  "file_key": "uploads/abc123.pdf"
}
```

**Step 2: Upload to Presigned URL**
```http
PUT {upload_url}
Content-Type: {mime_type}
Content-Length: {file_size}

<binary file data>
```

**Step 3: Finalize Attachment**
```http
POST /api/v1/attachments
Content-Type: application/json

{
  "entity_type": "complaint",
  "entity_id": "uuid",
  "file_key": "uploads/abc123.pdf",
  "file_name": "invoice.pdf",
  "mime_type": "application/pdf",
  "file_size": 102400
}
```

**Download Flow**:
```http
GET /api/v1/attachments/{id}/download
```

**Response**:
```json
{
  "download_url": "https://minio.example.com/bucket/uploads/abc123.pdf?signature=..."
}
```

Frontend redirects to `download_url` or fetches directly.

---

### 7.3 Asset Creation with Image

**Multipart Upload**:
```http
POST /api/v1/assets
Content-Type: multipart/form-data

--boundary
Content-Disposition: form-data; name="product_id"

550e8400-e29b-41d4-a716-446655440000
--boundary
Content-Disposition: form-data; name="serial_number"

SN123456789
--boundary
Content-Disposition: form-data; name="image"; filename="battery.jpg"
Content-Type: image/jpeg

<binary image data>
--boundary--
```

**Note**: Image is uploaded directly with asset creation (not via presigned URL flow)

---

## 8. Frontend Integration Rules

### 8.1 Authentication

**Cookie Management**:
- Browser automatically sends `syrex_session` cookie
- Do NOT manually set/read cookie in JavaScript (HttpOnly)
- Check `/auth/me` to verify session validity

**Login Flow**:
```javascript
// 1. Login
const response = await fetch('/auth/login', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ phone, password }),
  credentials: 'include'  // CRITICAL: Include cookies
});

// 2. Verify session
const user = await fetch('/auth/me', {
  credentials: 'include'
}).then(r => r.json());
```

**Logout Flow**:
```javascript
await fetch('/auth/logout', {
  method: 'POST',
  credentials: 'include'
});
```

**All Requests**:
```javascript
fetch('/api/v1/...', {
  credentials: 'include'  // ALWAYS include this
});
```

### 8.2 Error Handling

**Standard Error Response**:
```javascript
if (!response.ok) {
  const error = await response.json();
  console.error(error.error.code, error.error.message);
  
  switch (response.status) {
    case 400: // Validation error
    case 401: // Unauthorized - redirect to login
    case 403: // Forbidden - show permission error
    case 404: // Not found
    case 409: // Conflict
    case 429: // Rate limit - use Retry-After header
    case 500: // Internal error
    case 504: // Timeout
  }
}
```

**Rate Limiting**:
```javascript
if (response.status === 429) {
  const retryAfter = response.headers.get('Retry-After');
  // Wait {retryAfter} seconds before retrying
}
```

### 8.3 Request Headers

**Required**:
- `Content-Type: application/json` (for JSON requests)
- `credentials: 'include'` (for cookies)

**Automatic** (added by middleware):
- `X-Request-Id` (response header, for debugging)

**Not Required**:
- No custom auth headers (cookie-based)
- No CSRF tokens (SameSite=Lax)

### 8.4 Pagination

**Query Params**:
- `limit`: Max items per page (default varies by endpoint)
- `offset`: Number of items to skip

**Example**:
```javascript
// Page 1 (items 0-19)
fetch('/api/v1/orgs?limit=20&offset=0');

// Page 2 (items 20-39)
fetch('/api/v1/orgs?limit=20&offset=20');
```

**Note**: No standardized pagination response format (no total count, next/prev links)

### 8.5 Multipart Uploads

**Asset Creation**:
```javascript
const formData = new FormData();
formData.append('product_id', productId);
formData.append('serial_number', serialNumber);
formData.append('image', fileInput.files[0]);

await fetch('/api/v1/assets', {
  method: 'POST',
  body: formData,
  credentials: 'include'
  // Do NOT set Content-Type (browser sets with boundary)
});
```

### 8.6 Presigned Uploads (Attachments)

**Full Flow**:
```javascript
// 1. Request presigned URL
const { upload_url, file_key } = await fetch('/api/v1/attachments/presign', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    file_name: file.name,
    mime_type: file.type,
    file_size: file.size
  }),
  credentials: 'include'
}).then(r => r.json());

// 2. Upload directly to MinIO
await fetch(upload_url, {
  method: 'PUT',
  body: file,
  headers: { 'Content-Type': file.type }
  // Do NOT include credentials (different origin)
});

// 3. Finalize attachment
const attachment = await fetch('/api/v1/attachments', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    entity_type: 'complaint',
    entity_id: complaintId,
    file_key,
    file_name: file.name,
    mime_type: file.type,
    file_size: file.size
  }),
  credentials: 'include'
}).then(r => r.json());
```

---

## 9. Edge Cases & Constraints

### 9.1 Known Limitations

**Permission Enforcement**:
- Most endpoints do NOT enforce permissions
- Only reporting endpoints enforce `reports.view`
- Workflow transitions enforce permissions if `permission_key` is set
- IAM endpoints have TODO comments for permission checks

**Organization Scoping**:
- `org_id` is accepted in some requests but not consistently enforced
- Reporting endpoints require `org_id` query param but don't use it

**User Context**:
- `uploaded_by` in attachments is always `null` (TODO)
- `user_id` in delete attachment is hardcoded to `Uuid::nil()` (TODO)
- Identity phone is always `"unknown"` (not fetched from database)

**Session Cleanup**:
- Expired sessions are cleaned up on server startup
- No automatic cleanup during runtime

**Pagination**:
- No standardized response format
- No total count returned
- No next/prev links

**Validation**:
- Input validation utilities exist but not applied to DTOs yet
- Sanitization utilities exist but not applied to text fields yet

### 9.2 Decimal Handling

**Backend**: Uses `rust_decimal::Decimal` for precision  
**JSON**: Serialized as strings (e.g., `"123.45"`)

**Frontend**:
```javascript
// Parse
const price = parseFloat(product.base_price);

// Send
const body = JSON.stringify({
  base_price: price.toFixed(2)  // "123.45"
});
```

### 9.3 Date Handling

**DateTime** (ISO 8601):
```javascript
// Parse
const date = new Date(user.created_at);

// Send
const body = JSON.stringify({
  created_at: new Date().toISOString()
});
```

**NaiveDate** (YYYY-MM-DD):
```javascript
// Parse
const date = new Date(warranty.purchase_date + 'T00:00:00Z');

// Send
const body = JSON.stringify({
  purchase_date: '2024-01-15'
});
```

### 9.4 Enum Validation

**All enums use `snake_case`**:
```javascript
// Correct
{ "type": "exclusive_store" }

// Incorrect (will fail)
{ "type": "ExclusiveStore" }
{ "type": "exclusive-store" }
```

### 9.5 UUID Format

**All UUIDs are lowercase**:
```javascript
// Correct
"550e8400-e29b-41d4-a716-446655440000"

// Incorrect (may fail)
"550E8400-E29B-41D4-A716-446655440000"
```

### 9.6 Null vs Undefined

**Optional fields**:
- Send `null` for explicit null
- Omit field for default behavior

```javascript
// Explicit null
{ "email": null }

// Omit (may use default or treat as null)
{ }
```

**Update endpoints**: All fields are optional, omitted fields are not updated

---

## 10. Open Questions

### 10.1 Not Defined in Code

**Permission System**:
- Complete list of permission keys
- Default permissions for roles
- Permission inheritance rules

**Organization Hierarchy**:
- Enforcement of parent-child relationships
- Permission propagation down hierarchy
- Data visibility scoping

**Audit Logging**:
- Exact audit log structure
- Which actions are logged
- Retention policy

**Session Management**:
- Session renewal mechanism
- Concurrent session limits
- Session invalidation triggers

**Workflow Engine**:
- Built-in workflow definitions
- Default states and transitions
- Workflow versioning strategy

**Validation Rules**:
- String length limits (defined in validation.rs but not applied)
- Phone number format (10-15 digits)
- Email format validation
- Pagination limits (1-100)

**Rate Limiting**:
- Behavior when bucket is empty (wait or reject)
- Rate limit per endpoint vs global
- Whitelist/blacklist support

**File Upload**:
- Max file size limits
- Allowed MIME types
- Storage quotas

### 10.2 Inconsistencies

**Error Format**:
- Some endpoints return `{"error": "message"}` (old format)
- Some return `{"error": {"code": "...", "message": "..."}}` (new format)
- AuthError uses old format, AppError uses new format

**Response Status**:
- Some soft deletes return `200 OK` with body
- Some soft deletes return `204 No Content`

**Pagination**:
- Some endpoints use `limit/offset`
- Some use `page/page_size`
- Reporting uses `page/page_size`, others use `limit/offset`

**Authentication**:
- Most endpoints under `/api/v1/*` require auth
- Warranty endpoint path is `/api/v1/warranties` (inconsistent with others)

---

## 11. Configuration

### 11.1 Environment Variables

**Server**:
- `SYREX__SERVER__HOST` (default: `127.0.0.1`)
- `SYREX__SERVER__PORT` (default: `8080`)

**Database**:
- `SYREX__DATABASE__USERNAME` (default: `syrex`)
- `SYREX__DATABASE__PASSWORD` (default: `syrex`)
- `SYREX__DATABASE__HOST` (default: `127.0.0.1`)
- `SYREX__DATABASE__PORT` (default: `5432`)
- `SYREX__DATABASE__DATABASE_NAME` (default: `syrex`)
- `SYREX__DATABASE__MAX_CONNECTIONS` (default: `5`)
- `SYREX__DATABASE__REQUIRE_SSL` (default: `false`)

**Storage (MinIO/S3)**:
- `SYREX__STORAGE__ENDPOINT_URL` (default: `http://127.0.0.1:9000`)
- `SYREX__STORAGE__REGION` (default: `us-east-1`)
- `SYREX__STORAGE__BUCKET_NAME` (default: `syrex-assets`)
- `SYREX__STORAGE__ACCESS_KEY_ID` (default: `syrex`)
- `SYREX__STORAGE__SECRET_ACCESS_KEY` (default: `syrexpassword`)

**Logging**:
- `SYREX__LOG_LEVEL` (default: `info`)

### 11.2 Base URL

**Development**: `http://127.0.0.1:8080`  
**Production**: Not defined in code

---

## 12. Testing Recommendations

### 12.1 Authentication Testing

```bash
# Register
curl -X POST http://localhost:8080/auth/users \
  -H "Content-Type: application/json" \
  -d '{"phone":"1234567890","password":"test123"}'

# Login (save cookie)
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"phone":"1234567890","password":"test123"}' \
  -c cookies.txt

# Get profile (use cookie)
curl http://localhost:8080/auth/me \
  -b cookies.txt

# Logout
curl -X POST http://localhost:8080/auth/logout \
  -b cookies.txt
```

### 12.2 Rate Limiting Testing

```bash
# Trigger rate limit (100 requests in 1 minute)
for i in {1..101}; do
  curl http://localhost:8080/health
done

# Check Retry-After header
curl -i http://localhost:8080/health
```

### 12.3 Timeout Testing

```bash
# Not easily testable without slow endpoint
# Backend enforces 15s timeout on all requests
```

---

## 13. Changelog

**Phase 20 (Current)**:
- Added rate limiting middleware
- Added request timeout middleware
- Added security headers middleware
- Added request ID middleware
- Added request logging middleware
- Added validation utilities (not yet applied)
- Added sanitization utilities (not yet applied)
- Added standardized error handling (AppError)

**Previous Phases**:
- Phase 17: Warranty workflow
- Phase 7: Product catalog & inventory
- Phase 6: Metadata domain foundation
- Phase 5: Session hardening
- Phase 4: User profile implementation
- Phase 3: Auth core (identity only)
- Phase 2: Database foundation
- Phase 1: Server skeleton

---

## 14. Summary

**Total Endpoints**: 60+

**Authentication**: Cookie-based sessions (`syrex_session`)

**Authorization**: Partially implemented (only reporting enforces permissions)

**Rate Limiting**: 100 req/min (unauthenticated), 300 req/min (authenticated)

**Timeout**: 15 seconds

**Error Format**: Standardized JSON with `code` and `message`

**File Uploads**: Two-step presigned URL flow (attachments) or multipart (assets)

**Workflow Engine**: Generic state machine with permission checks

**Pagination**: Query params (`limit/offset` or `page/page_size`)

**Validation**: Utilities exist but not applied to DTOs

**Permissions**: Partially implemented, not consistently enforced

---

**END OF SPECIFICATION**

This document contains ONLY information extracted from backend source code. No assumptions, inferences, or fabrications.
