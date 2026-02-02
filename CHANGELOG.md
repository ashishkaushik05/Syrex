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
