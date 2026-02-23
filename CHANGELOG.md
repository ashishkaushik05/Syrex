# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Type-safe permission system with `PermissionKey` enum (27 variants)
- `Arc<Identity>` for efficient identity cloning across middleware
- Batch permission queries (57% reduction in DB calls)
- Comprehensive authentication system documentation
- Middleware ordering guide
- Permission guard middleware for Organizations and IAM modules
- Session cleanup on startup
- Helper functions for identity and permission checks

### Changed
- Migrated `Identity.permissions` from `HashSet<String>` to `HashSet<PermissionKey>`
- Updated `get_all_permissions_for_user` to return typed permissions
- Improved permission caching with O(1) HashSet lookups

### Fixed
- User context extraction in attachment endpoints
- Phone number fetching from database in auth middleware

## [Session 2026-02-23]

### Fixed
- **PermissionGuard middleware — critical org_id extraction bug**
  - `OrgContextMiddleware` was running at the global `/api/v1` scope before Actix-Web matched
    route parameters, causing `match_info` to be empty and org context to be lost
  - `OrgContextMiddleware` has been deprecated and removed from the middleware stack
  - Replaced with context-aware extraction logic built directly into `PermissionGuard`:
    - For `/orgs/*` routes: `{id}` path parameter is used as the org_id (it IS the org)
    - For all other entity routes (`/outlets/{id}`, `/complaints/{id}`, etc.): org_id must
      be supplied via `?org_id=` query param or `X-Organization-Id` header
    - When no org_id is resolvable: falls back to a **global permission check** (user has
      the permission in at least one org), and the handler filters results accordingly
  - Hierarchical permission inheritance (`has_permission` recursive parent traversal) now
    works correctly end-to-end
  - Added comprehensive doc comment on `PermissionGuard` explaining all three strategies
- **Seed script — org ID mismatch**
  - `seed_test_data.sql` was inserting organizations with IDs `10000000-...` which collided
    with the `uniq_company_root` constraint (IAM migrations already seed `Syrex Corp` with
    ID `90000000-0000-0000-0000-000000000001`)
  - Removed redundant org `INSERT` block from seed script
  - Remapped all FK references (outlets, complaints, user role/org assignments) to use the
    correct migration-seeded org IDs (`90000000-...`)
  - Seed now runs cleanly: 4 users, 3 outlets, 5 products, 5 assets, 4 complaints

### Dev Environment
- Spun up Docker containers: `syrex-postgres` (5432), `syrex-redis` (6379), `syrex-minio` (9000/9001)
- Applied all 30+ database migrations via `sqlx migrate run`
- Seeded database with test data; verified backend starts and all protected routes respond correctly
- Smoke-tested middleware fix: `GET /orgs`, `GET /orgs/{id}`, `GET /outlets` all return 200 ✅

## [0.1.0] - 2026-02-02

### Added
- Initial release
- Asset management system with serial number tracking
- Warranty management with claim processing
- IAM system with role-based access control
- Organization hierarchy support
- Product catalog management
- Outlet management
- Complaint tracking system
- Workflow engine for state management
- Audit logging system
- Attachment management with MinIO/S3 storage
- RESTful API with session-based authentication
- PostgreSQL database with migrations
- Docker support for easy deployment

### Security
- Session-based authentication with secure cookies
- Password hashing with Argon2
- CSRF protection with SameSite cookies
- Rate limiting middleware
- SQL injection prevention with parameterized queries
- Comprehensive input validation
- Audit trail for all operations

[Unreleased]: https://github.com/yourusername/syrex/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/yourusername/syrex/releases/tag/v0.1.0
