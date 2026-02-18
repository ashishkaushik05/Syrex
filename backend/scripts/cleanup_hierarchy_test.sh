#!/bin/bash
set -e

# Configuration
API_URL="http://localhost:8080/api/v1"
ADMIN_EMAIL="admin@syrex.com"
ADMIN_PASSWORD="adminpassword"

# 1. Login as Admin
echo "Logging in as Admin..."
LOGIN_RES=$(curl -s -X POST $API_URL/auth/login \
  -H "Content-Type: application/json" \
  -d "{\"email\": \"$ADMIN_EMAIL\", \"password\": \"$ADMIN_PASSWORD\"}")

TOKEN=$(echo $LOGIN_RES | grep -o '"token":"[^"]*' | cut -d'"' -f4)

if [ -z "$TOKEN" ]; then
  echo "Login failed. Response: $LOGIN_RES"
  exit 1
fi

echo "Logged in. Token acquired."

# 2. List Orgs to find ID
echo "Searching for 'Hierarchy Test Corp'..."
LIST_RES=$(curl -s -X GET "$API_URL/orgs?search=Hierarchy%20Test%20Corp" \
  -H "Authorization: Bearer $TOKEN")

ORG_ID=$(echo $LIST_RES | grep -o '"id":"[^"]*","name":"Hierarchy Test Corp"' | cut -d'"' -f4)

if [ -z "$ORG_ID" ]; then
  echo "Org not found. Nothing to clean up."
  exit 0
fi

echo "Found Org ID: $ORG_ID"

# 3. Delete Org
echo "Deleting Org $ORG_ID..."
DELETE_RES=$(curl -s -X DELETE "$API_URL/orgs/$ORG_ID" \
  -H "Authorization: Bearer $TOKEN")

echo "Delete response: $DELETE_RES"
echo "Cleanup complete."
