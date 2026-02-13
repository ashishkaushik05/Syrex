# Syrex API Specification (v1)

## 1. Overview
Base URL: `<host>`
API Version: `v1` (for core modules)
Auth Version: Top-level `/auth`

## 2. Authentication & Context
**Primary Method (Browser)**: `HttpOnly` Session Cookies (`syrex_session`).
**Secondary Method (Mobile/API)**: `Authorization: Bearer <token>` header.

> [!IMPORTANT]
> The frontend should rely on **Cookies** for all browser-based interactions to ensure security and automatic session management.

### Organization Context Resolution
The backend resolves the active Organization ID (`org_id`) in the following order of precedence:
1.  **Header**: `X-Organization-Id: <uuid>` (Preferred for API calls)
2.  **Query Param**: `?org_id=<uuid>` (Useful for direct links/reports)
3.  **Path Param**: `/orgs/{org_id}/...` (Explicit resources)

### Auth Routes
**Base Path**: `/auth`

| Method | Endpoint | Description | Permissions |
|:--- |:--- |:--- |:--- |
| `POST` | `/login` | Login and create session | Public |
| `POST` | `/logout` | Logout and invalidate session | Public |
| `GET` | `/me` | **Get Context** (Profile + Orgs + Permissions) | Authenticated |

#### `GET /auth/me` Response
This is the **bootstrapping endpoint** for the frontend. It returns everything needed to render the initial state.

```json
{
  "user": {
    "id": "uuid",
    "email": "user@syrex.com",
    "name": "John Doe",
    "phone": "+1234567890"
  },
  "sessions": [ ... ],
  "organizations": [
    {
      "id": "uuid",
      "name": "Acme Corp",
      "role": "Admin",
      "permissions": ["org:manage", "user:view"]
    }
  ],
  "active_org_id": "uuid" // Optional, if one is set in session
}
```

## 5. Global Standards

### 5.1. Response Envelopes
All successful interactions return data directly or wrapped in a standard envelope.

**Pagination Envelope**:
Used for all list endpoints (`GET /products`, `GET /complaints`, etc.).
```json
{
  "data": [ ... ],
  "pagination": {
    "page": 1,
    "limit": 20,
    "total_items": 150,
    "total_pages": 8
  }
}
```

### 5.2. Error Format
All errors (4xx, 5xx) return this consistent structure. Frontend should build a universal error handler around this.

```json
{
  "error": {
    "code": "validation_error", // canonical snake_case code
    "message": "The input data was invalid", // Human readable
    "fields": [ // Optional: For form validation
      {
        "field": "phone",
        "code": "invalid_format",
        "message": "Phone number must be 10 digits"
      }
    ]
  }
}
```

### 5.3. Date & Time
- All timestamps are returned in **ISO 8601 UTC**: `2023-10-27T10:00:00Z`.
- Frontend is responsible for localizing timezones.

### 5.4. Organization Context
- **Global Data**: Admin-only routes (e.g. `GET /auth/users`) do not need `org_id`.
- **Org-Scoped Data**: Almost all `v1` routes (`/products`, `/complaints`) **REQUIRE** an `org_id` context. If missing, the API will return `400 Bad Request` or `403 Forbidden`.

## 3. Core Modules (API v1)
**Base Path**: `/api/v1`
All routes in this section require authentication. Most require specific permissions via `PermissionGuard`.

### 3.1 Organization `org`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/orgs` | List organizations | `org:view` |
| `POST` | `/orgs` | Create organization | `org:manage` |
| `GET` | `/orgs/{id}` | Get organization details | `org:view` |
| `PATCH` | `/orgs/{id}` | Update organization | `org:manage` |
| `DELETE` | `/orgs/{id}` | Delete organization | `org:manage` |
| `POST` | `/orgs/{id}/restore` | Restore organization | `org:manage` |
| `GET` | `/orgs/{id}/users` | List users in org | `org:view` |
| `POST` | `/orgs/{id}/users` | Add user to org | `org:manage` |
| `PATCH` | `/orgs/{id}/users/{user_id}` | Update user in org | `org:manage` |
| `DELETE` | `/orgs/{id}/users/{user_id}` | Remove user from org | `org:manage` |
| `GET` | `/orgs/{id}/hierarchy` | Get org hierarchy | `org:view` |

### 3.2 IAM `iam`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/iam/roles` | List roles | `iam:view` |
| `POST` | `/iam/roles` | Create role | `iam:manage` |
| `GET` | `/iam/roles/{id}` | Get role details | `iam:view` |
| `GET` | `/iam/roles/{id}/permissions` | List permissions for role | `iam:view` |
| `POST` | `/iam/roles/{id}/permissions` | Attach permission to role | `iam:manage` |
| `DELETE` | `/iam/roles/{id}/permissions/{perm_id}` | Detach permission | `iam:manage` |
| `GET` | `/iam/permissions` | List all permissions | `iam:view` |
| `POST` | `/iam/permissions` | Create permission | `iam:manage` |
| `GET` | `/iam/permissions/{id}` | Get permission details | `iam:view` |
| `POST` | `/orgs/{org_id}/users/{user_id}/roles` | Assign role to user | `iam:manage` |
| `DELETE` | `/orgs/{org_id}/users/{user_id}/roles/{role_id}` | Unassign role | `iam:manage` |

### 3.3 Catalog (Products) `catalog`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/products` | List products | `catalog:read` |
| `POST` | `/products` | Create product | `catalog:write` |
| `GET` | `/products/{id}` | Get product details | `catalog:read` |
| `PATCH` | `/products/{id}` | Update product | `catalog:write` |
| `DELETE` | `/products/{id}` | Delete product | `catalog:delete` |

### 3.4 Inventory (Assets) `inventory`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/inventory/assets` | List assets | `assets:read` |
| `POST` | `/inventory/assets` | Create asset (Multipart/JSON) | `assets:write` |
| `GET` | `/inventory/assets/{id}` | Get asset details | `assets:read` |
| `PATCH` | `/inventory/assets/{id}` | Update asset | `assets:write` |
| `POST` | `/inventory/assets/batch` | Batch create assets | `assets:write` |
| `POST` | `/inventory/assets/batch/transfer` | Batch transfer assets | `assets:write` |
| `POST` | `/inventory/assets/batch/delete` | Batch delete assets | `assets:delete` |
| `POST` | `/inventory/assets/{id}/transfer` | Transfer asset | `assets:write` |
| `POST` | `/inventory/assets/{id}/sold` | Mark asset as sold | `assets:write` |

### 3.5 Outlet `outlet`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/outlets` | List outlets | `outlet:read` |
| `POST` | `/outlets` | Create outlet | `outlet:write` |
| `GET` | `/outlets/{id}` | Get outlet details | `outlet:read` |
| `PATCH` | `/outlets/{id}` | Update outlet | `outlet:write` |
| `DELETE` | `/outlets/{id}` | Delete outlet | `outlet:delete` |
| `POST` | `/outlets/batch` | Batch create/update | `outlet:write` |
| `POST` | `/outlets/{id}/restore` | Restore outlet | `outlet:write` |

### 3.6 Complaint `complaint`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/complaints` | List complaints | `complaint:read` |
| `POST` | `/complaints` | Create complaint | `complaint:write` |
| `GET` | `/complaints/{id}` | Get complaint details | `complaint:read` |
| `PATCH` | `/complaints/{id}` | Update complaint | `complaint:write` |
| `PATCH` | `/complaints/{id}/assign` | Assign engineer | `complaint:write` |
| `PATCH` | `/complaints/{id}/resolve` | Resolve complaint | `complaint:write` |
| `PATCH` | `/complaints/{id}/reject` | Reject complaint | `complaint:write` |
| `PATCH` | `/complaints/{id}/close` | Close complaint | `complaint:write` |
| `POST` | `/complaints/{id}/warranty` | Create warranty from complaint | `warranty:write` |

### 3.7 Warranty `warranty`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/warranties` | List warranties | `warranty:read` |
| `POST` | `/warranties` | Create warranty | `warranty:write` |
| `GET` | `/warranties/{id}` | Get warranty details | `warranty:read` |
| `POST` | `/warranties/{id}/transition` | Transition warranty state | `warranty:write` |
| `PUT` | `/warranties/{id}/test-report` | Update test report | `warranty:write` |
| `POST` | `/warranties/{id}/replacement` | Execute replacement | `warranty:write` |

### 3.8 Workflow `workflow`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `POST` | `/workflow/definitions` | Create workflow definition | `workflow:manage` |
| `GET` | `/workflow/definitions` | List definitions | `workflow:manage` |
| `GET` | `/workflow/definitions/{id}` | Get definition | `workflow:manage` |
| `DELETE` | `/workflow/definitions/{id}` | Delete definition | `workflow:manage` |
| `POST` | `/workflow/definitions/{id}/states` | Add state | `workflow:manage` |
| `GET` | `/workflow/definitions/{id}/states` | List states | `workflow:manage` |
| `POST` | `/workflow/definitions/{id}/transitions` | Add transition | `workflow:manage` |
| `GET` | `/workflow/definitions/{id}/transitions` | List transitions | `workflow:manage` |
| `POST` | `/workflow/instances` | Create workflow instance | `workflow:execute` |
| `GET` | `/workflow/instances` | List instances | `workflow:execute` |
| `GET` | `/workflow/instances/{id}` | Get instance | `workflow:execute` |
| `POST` | `/workflow/instances/{id}/transition` | Transition instance | `workflow:execute` |
| `GET` | `/workflow/instances/{id}/history` | Get instance history | `workflow:execute` |

### 3.9 Audit `audit`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/audit/entity/{type}/{id}` | List logs by entity | `audit:view` |
| `GET` | `/audit/org/{id}` | List logs by org | `audit:view` |
| `GET` | `/audit/user/{id}` | List logs by user | `audit:view` |

### 3.10 Attachments `attachment`
| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/attachments/{id}/download` | Get download URL | `attachment:read` |
| `GET` | `/attachments/entity/{type}/{id}` | List by entity | `attachment:read` |
| `POST` | `/attachments/presign` | Get upload URL | `attachment:write` |
| `POST` | `/attachments` | Finalize upload | `attachment:write` |
| `DELETE` | `/attachments/{id}` | Delete attachment | `attachment:delete` |

### 3.11 Reporting `reporting`
All endpoints require `reports:view` unless specified explicitly.

| Method | Endpoint | Description | Required Permission |
|:--- |:--- |:--- |:--- |
| `GET` | `/reports/inventory/stock` | Inventory stock report | `reports:view` |
| `GET` | `/reports/complaints/summary` | Complaints summary | `reports:view` |
| `GET` | `/reports/complaints` | Complaints list report | `reports:view` |
| `GET` | `/reports/warranty/summary` | Warranty summary | `reports:view` |
| `GET` | `/reports/assets/failure-rate` | Failure rate report | `reports:view` |
| `GET` | `/reports/dashboard` | Dashboard stats | `reports:view` |
| `GET` | `/export/assets` | Export assets CSV | `reports:export` |
| `GET` | `/export/complaints` | Export complaints CSV | `reports:export` |
| `GET` | `/export/warranties` | Export warranties CSV | `reports:export` |
| `GET` | `/export/audit` | Export audit logs CSV | `reports:export` |

### 3.12 Analytics `analytics`
All endpoints require `reports:view`.

| Method | Endpoint | Description |
|:--- |:--- |:--- |
| `GET` | `/analytics/warranty-trend` | Warranty trends |
| `GET` | `/analytics/sales-trend` | Sales trends |
| `GET` | `/analytics/top-outlets` | Top outlets |
| `GET` | `/analytics/complaint-trend` | Complaint trends |
| `GET` | `/analytics/top-products` | Top products |

## 4. Permissions Map
The following `PermissionKey` values are used across the system:

- **Org**: `org:manage`, `org:view`
- **IAM**: `iam:manage`, `iam:view`
- **Catalog**: `catalog:read`, `catalog:write`, `catalog:delete`
- **Assets**: `assets:read`, `assets:write`, `assets:delete`
- **Outlet**: `outlet:read`, `outlet:write`, `outlet:delete`
- **Complaint**: `complaint:read`, `complaint:write`
- **Warranty**: `warranty:read`, `warranty:write`
- **Workflow**: `workflow:manage`, `workflow:execute`
- **Audit**: `audit:view`
- **Attachment**: `attachment:read`, `attachment:write`, `attachment:delete`
- **Reports**: `reports:view`, `reports:export`

## 5. Errors
Standard error format:
```json
{
  "error": "Short error code or description",
  "message": "Detailed error message"
}
```
Common Status Codes:
- `200/201`: Success
- `400`: Bad Request (Validation failed)
- `401`: Unauthorized (Missing or invalid session/token)
- `403`: Forbidden (Missing required permission)
- `404`: Not Found
- `422`: Unprocessable Entity
- `500`: Internal Server Error
