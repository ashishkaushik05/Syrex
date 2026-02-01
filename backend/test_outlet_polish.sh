#!/bin/bash
# Test script for Outlet production polish features

BASE_URL="http://localhost:8080/api/v1/outlets"

echo "=== Testing Outlet Production Polish Features ==="
echo

# 1. Create a test outlet
echo "1. Creating test outlet..."
OUTLET_RESPONSE=$(curl -s -X POST "$BASE_URL" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Test Outlet for Polish",
    "outlet_type": "dealer",
    "phone": "1234567890",
    "city": "Test City"
  }')

OUTLET_ID=$(echo "$OUTLET_RESPONSE" | jq -r '.id')
echo "Created outlet with ID: $OUTLET_ID"
echo "$OUTLET_RESPONSE" | jq '.'
echo

# 2. Test pagination - list with limit
echo "2. Testing pagination (limit=2)..."
curl -s -X GET "$BASE_URL?limit=2" | jq '.'
echo

# 3. Test pagination - list with offset
echo "3. Testing pagination (limit=2, offset=1)..."
curl -s -X GET "$BASE_URL?limit=2&offset=1" | jq '.'
echo

# 4. Soft delete the outlet
echo "4. Soft deleting outlet..."
curl -s -X DELETE "$BASE_URL/$OUTLET_ID"
echo "Soft deleted outlet"
echo

# 5. Verify outlet is not in default list
echo "5. Verifying outlet not in default list (should exclude deleted)..."
curl -s -X GET "$BASE_URL" | jq "map(select(.id == \"$OUTLET_ID\"))"
echo

# 6. List with include_deleted=true
echo "6. Listing with include_deleted=true (should show deleted outlet)..."
curl -s -X GET "$BASE_URL?include_deleted=true" | jq "map(select(.id == \"$OUTLET_ID\"))"
echo

# 7. Restore the outlet
echo "7. Restoring outlet..."
curl -s -X POST "$BASE_URL/$OUTLET_ID/restore"
echo "Restored outlet"
echo

# 8. Verify outlet is back in default list
echo "8. Verifying outlet is back in list..."
curl -s -X GET "$BASE_URL" | jq "map(select(.id == \"$OUTLET_ID\"))"
echo

# 9. Clean up - delete again
echo "9. Cleaning up..."
curl -s -X DELETE "$BASE_URL/$OUTLET_ID"
echo "Deleted outlet"
echo

echo "=== Test Complete ==="
