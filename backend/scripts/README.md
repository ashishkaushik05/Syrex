# Syrex Backend Manual API Test Suite

Comprehensive testing setup for the Syrex backend API with database seeding, server management, and automated test scripts.

## Overview

This test suite provides:
- **Database seeding** with realistic test data
- **Server startup** with proper logging and low system priority
- **Comprehensive API tests** covering all endpoints and edge cases
- **Security testing** including SQL injection, XSS, and permission checks

## Prerequisites

- Docker (for PostgreSQL)
- Rust and Cargo
- Node.js and npm
- PostgreSQL container named `syrex-postgres` running

## Quick Start

### 1. Install Node.js Dependencies

```bash
cd scripts
npm install
```

### 2. Start the Test Server

```bash
./scripts/start_test_server.sh
```

This script will:
- Reset the database
- Run all migrations
- Seed test data
- Build the server in release mode
- Start the server with debug logging and low system priority (nice/ionice)

### 3. Run API Tests (in a new terminal)

```bash
cd scripts
npm test
```

Or directly:

```bash
./scripts/test-api.js
```

## Test Data

The seeding script creates:

### Test Users
- **Admin**: `test.admin@example.com` / `password123`
- **Manager**: `test.manager@example.com` / `password123`
- **Staff**: `test.staff@example.com` / `password123`
- **Unverified**: `test.unverified@example.com` / `password123`

### Test Organizations
- Test Headquarters (HQ)
- Test Outlet 1 (Pune)
- Test Outlet 2 (Bangalore)

### Test Assets
- 5 assets in various states (in_stock, sold, in_repair, in_transit, defective)
- Different product types (laptops, smartphones, tablets, headphones)

### Test Complaints
- 4 complaints in different statuses (open, in_progress, resolved, cancelled)

### Test Warranties
- 3 warranties (active, extended, expired)

## Test Coverage

The test suite includes **50+ tests** covering:

### Authentication
- ✓ Valid login (admin, manager, staff)
- ✓ Invalid credentials
- ✓ Non-existent users
- ✓ SQL injection attempts
- ✓ Access without token
- ✓ Invalid token

### User Management
- ✓ Get profile
- ✓ Update profile
- ✓ XSS in profile fields
- ✓ Very long names

### Organizations
- ✓ List organizations
- ✓ Create organization
- ✓ Invalid data validation
- ✓ Missing required fields

### Inventory
- ✓ List assets with pagination
- ✓ Create assets
- ✓ Update asset status
- ✓ Batch operations
- ✓ Invalid UUIDs
- ✓ Duplicate serial numbers
- ✓ Invalid pagination parameters

### Complaints
- ✓ List complaints
- ✓ Create complaints
- ✓ Update status
- ✓ Permission checks

### Warranties
- ✓ List warranties
- ✓ Create warranties
- ✓ Date validation

### IAM
- ✓ List roles and permissions
- ✓ Permission checks for non-admin users

### Edge Cases
- ✓ Extremely large payloads
- ✓ Concurrent requests
- ✓ SQL injection in search
- ✓ Unicode characters
- ✓ Special characters

## Configuration

Edit `scripts/test-config.json` to customize:
- API base URL
- Test credentials
- Timeout settings
- Expected response codes

## Logging

The server runs with `RUST_LOG=debug` to provide detailed logs for:
- Authentication attempts
- Permission checks
- Database queries
- API requests and responses

## Manual Database Seeding

To seed the database without starting the server:

```bash
docker exec -i syrex-postgres psql -U syrex -d syrex < scripts/seed_test_data.sql
```

## Cleanup

To reset the database:

```bash
docker exec -i syrex-postgres psql -U syrex -d template1 -c "DROP DATABASE IF EXISTS syrex; CREATE DATABASE syrex;"
cargo sqlx migrate run
```

## Troubleshooting

### Server won't start
- Check if PostgreSQL container is running: `docker ps | grep syrex-postgres`
- Verify database connection in `.env` file
- Check if port 8080 is available

### Tests failing
- Ensure server is running on `http://localhost:8080`
- Check server logs for errors
- Verify test data was seeded correctly

### Permission errors
- Ensure migrations ran successfully
- Check that role-permission assignments exist in database

## Contributing

When adding new endpoints:
1. Add test data to `seed_test_data.sql`
2. Add tests to `test-api.js`
3. Update this README with new test coverage
