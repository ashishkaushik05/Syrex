#!/bin/bash
set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}========================================${NC}"
echo -e "${GREEN}Starting Syrex Backend Test Server${NC}"
echo -e "${GREEN}========================================${NC}"

# Configuration
DB_NAME="syrex"
DB_USER="syrex"
DB_CONTAINER="syrex-postgres"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BACKEND_DIR="$(dirname "$SCRIPT_DIR")"

# Step 1: Reset Database
echo -e "\n${YELLOW}[1/5] Resetting database...${NC}"
docker exec -i $DB_CONTAINER psql -U $DB_USER -d template1 <<EOF
SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '$DB_NAME' AND pid <> pg_backend_pid();
DROP DATABASE IF EXISTS $DB_NAME;
CREATE DATABASE $DB_NAME;
EOF

if [ $? -eq 0 ]; then
    echo -e "${GREEN}✓ Database reset complete${NC}"
else
    echo -e "${RED}✗ Database reset failed${NC}"
    exit 1
fi

# Step 2: Run Migrations
echo -e "\n${YELLOW}[2/5] Running migrations...${NC}"
cd "$BACKEND_DIR"
cargo sqlx migrate run

if [ $? -eq 0 ]; then
    echo -e "${GREEN}✓ Migrations complete${NC}"
else
    echo -e "${RED}✗ Migrations failed${NC}"
    exit 1
fi

# Step 3: Seed Test Data
echo -e "\n${YELLOW}[3/5] Seeding test data...${NC}"
docker exec -i $DB_CONTAINER psql -U $DB_USER -d $DB_NAME < "$SCRIPT_DIR/seed_test_data.sql"

if [ $? -eq 0 ]; then
    echo -e "${GREEN}✓ Test data seeded${NC}"
else
    echo -e "${RED}✗ Test data seeding failed${NC}"
    exit 1
fi

# Step 4: Build Server
echo -e "\n${YELLOW}[4/5] Building server (release mode)...${NC}"
cargo build --release

if [ $? -eq 0 ]; then
    echo -e "${GREEN}✓ Build complete${NC}"
else
    echo -e "${RED}✗ Build failed${NC}"
    exit 1
fi

# Step 5: Start Server
echo -e "\n${YELLOW}[5/5] Starting server with low priority and debug logging...${NC}"
echo -e "${GREEN}Server will be available at: http://localhost:8080${NC}"
echo -e "${GREEN}Press Ctrl+C to stop the server${NC}"
echo -e "${GREEN}========================================${NC}\n"

# Set environment variables for detailed logging
export RUST_LOG=debug
export RUST_BACKTRACE=1

# Start server with nice (low CPU priority) and ionice (low I/O priority)
nice -n 19 ionice -c 3 ./target/release/backend
