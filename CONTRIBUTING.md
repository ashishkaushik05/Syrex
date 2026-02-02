# Contributing to Syrex

First off, thank you for considering contributing to Syrex! 🎉

It's people like you that make Syrex such a great tool. We welcome contributions from everyone, whether you're fixing a typo, adding a feature, or improving documentation.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [How Can I Contribute?](#how-can-i-contribute)
- [Development Setup](#development-setup)
- [Pull Request Process](#pull-request-process)
- [Coding Standards](#coding-standards)
- [Commit Message Guidelines](#commit-message-guidelines)
- [Testing Guidelines](#testing-guidelines)

## Code of Conduct

This project and everyone participating in it is governed by our Code of Conduct. By participating, you are expected to uphold this code. Please report unacceptable behavior to the project maintainers.

### Our Standards

- **Be Respectful**: Treat everyone with respect and kindness
- **Be Collaborative**: Work together and help each other
- **Be Professional**: Keep discussions focused and constructive
- **Be Inclusive**: Welcome newcomers and diverse perspectives

## How Can I Contribute?

### Reporting Bugs

Before creating bug reports, please check existing issues to avoid duplicates. When creating a bug report, include:

- **Clear title and description**
- **Steps to reproduce** the issue
- **Expected vs actual behavior**
- **Environment details** (OS, Rust version, PostgreSQL version)
- **Error messages or logs**
- **Screenshots** if applicable

**Bug Report Template:**

```markdown
**Description**
A clear description of the bug.

**To Reproduce**
Steps to reproduce the behavior:
1. Go to '...'
2. Click on '...'
3. See error

**Expected Behavior**
What you expected to happen.

**Actual Behavior**
What actually happened.

**Environment**
- OS: [e.g., Ubuntu 22.04]
- Rust: [e.g., 1.75.0]
- PostgreSQL: [e.g., 15.2]

**Additional Context**
Any other context about the problem.
```

### Suggesting Features

Feature suggestions are welcome! Please:

- **Check existing feature requests** to avoid duplicates
- **Provide a clear use case** for the feature
- **Explain why this would be useful** to most users
- **Consider implementation complexity**

**Feature Request Template:**

```markdown
**Feature Description**
A clear description of the feature.

**Use Case**
Why do you need this feature? What problem does it solve?

**Proposed Solution**
How would you like this to work?

**Alternatives Considered**
What alternatives have you considered?

**Additional Context**
Any other context or screenshots.
```

### Improving Documentation

Documentation improvements are always appreciated! This includes:

- Fixing typos or grammatical errors
- Adding examples or clarifications
- Improving API documentation
- Creating tutorials or guides
- Translating documentation

### Contributing Code

We love code contributions! Here's how to get started:

1. **Find an issue** to work on (or create one)
2. **Comment on the issue** to let others know you're working on it
3. **Fork the repository**
4. **Create a branch** for your changes
5. **Make your changes** following our coding standards
6. **Test your changes** thoroughly
7. **Submit a pull request**

## Development Setup

### Prerequisites

- Rust 1.75 or higher
- PostgreSQL 15 or higher
- MinIO (or S3-compatible storage)
- Git

### Setup Steps

```bash
# 1. Fork and clone the repository
git clone https://github.com/YOUR_USERNAME/syrex.git
cd syrex

# 2. Add upstream remote
git remote add upstream https://github.com/ORIGINAL_OWNER/syrex.git

# 3. Install development tools
cargo install cargo-watch cargo-tarpaulin sqlx-cli

# 4. Setup environment
cp backend/.env.example backend/.env
# Edit .env with your configuration

# 5. Setup database
createdb syrex
cd backend
sqlx migrate run

# 6. Run tests to verify setup
cargo test

# 7. Start development server
cargo watch -x run
```

### Development Workflow

```bash
# Create a feature branch
git checkout -b feature/my-awesome-feature

# Make changes and test
cargo watch -x test

# Format code
cargo fmt

# Run linter
cargo clippy -- -D warnings

# Commit changes
git add .
git commit -m "feat: add awesome feature"

# Push to your fork
git push origin feature/my-awesome-feature

# Create pull request on GitHub
```

## Pull Request Process

### Before Submitting

- [ ] Code follows the project's coding standards
- [ ] All tests pass (`cargo test`)
- [ ] Code is formatted (`cargo fmt`)
- [ ] Linter passes (`cargo clippy`)
- [ ] New tests added for new features
- [ ] Documentation updated if needed
- [ ] Commit messages follow guidelines
- [ ] Branch is up to date with main

### PR Checklist

When submitting a pull request:

1. **Fill out the PR template** completely
2. **Link related issues** using keywords (Fixes #123)
3. **Describe your changes** clearly
4. **Add screenshots** for UI changes
5. **Request review** from maintainers

### PR Review Process

1. **Automated checks** must pass (CI/CD)
2. **Code review** by at least one maintainer
3. **Address feedback** promptly
4. **Squash commits** if requested
5. **Merge** once approved

## Coding Standards

### Rust Style Guide

We follow the official Rust style guide with these additions:

#### Code Organization

```rust
// 1. External crate imports
use actix_web::{web, HttpResponse};
use sqlx::PgPool;

// 2. Internal crate imports
use crate::auth::models::Identity;
use crate::business::metadata::UserId;

// 3. Module declarations
mod models;
mod service;
mod repo;

// 4. Type definitions
type Result<T> = std::result::Result<T, Error>;

// 5. Constants
const MAX_PAGE_SIZE: i64 = 100;

// 6. Function implementations
```

#### Naming Conventions

- **Types**: `PascalCase` (e.g., `UserProfile`, `AssetStatus`)
- **Functions**: `snake_case` (e.g., `create_user`, `get_asset_by_id`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`)
- **Modules**: `snake_case` (e.g., `auth`, `inventory`)

#### Error Handling

```rust
// ✅ Good: Use Result and proper error types
pub async fn create_user(pool: &PgPool, req: CreateUserRequest) 
    -> Result<User, AuthError> {
    // Implementation
}

// ❌ Bad: Don't use unwrap() in production code
let user = get_user().unwrap(); // Never do this!

// ✅ Good: Use ? operator or proper error handling
let user = get_user()?;
```

#### Documentation

```rust
/// Purpose: Create a new user in the system
/// Inputs: 
///   - pool: Database connection pool
///   - req: User creation request with phone and name
/// Output: Created user with generated ID
/// Errors: 
///   - AuthError::DuplicatePhone if phone already exists
///   - AuthError::Database on database errors
pub async fn create_user(
    pool: &PgPool, 
    req: CreateUserRequest
) -> Result<User, AuthError> {
    // Implementation
}
```

#### Type Safety

```rust
// ✅ Good: Use NewType pattern for IDs
pub struct UserId(pub Uuid);
pub struct OrganizationId(pub Uuid);

// ✅ Good: Use enums for states
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetStatus {
    Manufactured,
    InStock,
    Sold,
    Returned,
}

// ❌ Bad: Don't use raw strings for states
let status = "manufactured"; // Type-unsafe!
```

### Database Queries

```rust
// ✅ Good: Use SQLx compile-time checked queries
let user = sqlx::query_as!(
    User,
    r#"SELECT id, phone, name FROM users WHERE id = $1"#,
    user_id.0
)
.fetch_one(pool)
.await?;

// ✅ Good: Use transactions for multiple operations
let mut tx = pool.begin().await?;
// Multiple queries
tx.commit().await?;

// ✅ Good: Use indexes for common queries
// Add migration: CREATE INDEX idx_assets_serial ON assets(serial_number);
```

### Testing Standards

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_user_success() {
        // Arrange
        let pool = setup_test_db().await;
        let req = CreateUserRequest {
            phone: "+1234567890".to_string(),
            name: "Test User".to_string(),
        };

        // Act
        let result = create_user(&pool, req).await;

        // Assert
        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.phone, "+1234567890");
    }

    #[tokio::test]
    async fn test_create_user_duplicate_phone() {
        // Test error cases
    }
}
```

## Commit Message Guidelines

We follow the [Conventional Commits](https://www.conventionalcommits.org/) specification.

### Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Types

- **feat**: New feature
- **fix**: Bug fix
- **docs**: Documentation changes
- **style**: Code style changes (formatting, no logic change)
- **refactor**: Code refactoring
- **perf**: Performance improvements
- **test**: Adding or updating tests
- **chore**: Maintenance tasks

### Examples

```bash
# Feature
feat(auth): add session renewal endpoint

Implements POST /auth/refresh for session renewal.
Includes rate limiting and validation.

Closes #123

# Bug fix
fix(inventory): prevent duplicate serial numbers

Added unique constraint on serial_number column
and proper error handling.

Fixes #456

# Documentation
docs(readme): update installation instructions

Added Docker setup section and troubleshooting guide.

# Refactoring
refactor(iam): migrate to type-safe permissions

- Changed HashSet<String> to HashSet<PermissionKey>
- Updated all permission checks
- Added comprehensive tests

Breaking change: Permission strings now use enums
```

## Testing Guidelines

### Test Coverage

- **Unit Tests**: Test individual functions and methods
- **Integration Tests**: Test API endpoints and workflows
- **Database Tests**: Test repository layer with test database
- **Performance Tests**: Benchmark critical paths

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_create_user

# Run with output
cargo test -- --nocapture

# Run with coverage
cargo tarpaulin --out Html

# Run integration tests only
cargo test --test '*'
```

### Writing Tests

```rust
// Unit test
#[test]
fn test_permission_key_parsing() {
    let key: PermissionKey = "org:manage".parse().unwrap();
    assert_eq!(key, PermissionKey::OrgManage);
}

// Async test
#[tokio::test]
async fn test_create_asset() {
    let pool = setup_test_db().await;
    // Test implementation
}

// Integration test (in tests/ directory)
#[actix_web::test]
async fn test_api_create_user() {
    let app = test::init_service(App::new().configure(configure)).await;
    let req = test::TestRequest::post()
        .uri("/auth/users")
        .set_json(&json!({"phone": "+1234567890"}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
}
```

## Getting Help

- **Documentation**: Check the [docs/](docs/) directory
- **Issues**: Search [existing issues](https://github.com/yourusername/syrex/issues)
- **Discussions**: Ask in [GitHub Discussions](https://github.com/yourusername/syrex/discussions)
- **Discord**: Join our community (link coming soon)

## Recognition

Contributors will be recognized in:

- **README.md** - Contributors section
- **Release Notes** - Feature credits
- **GitHub Contributors** - Automatic recognition

Thank you for contributing to Syrex! 🚀
