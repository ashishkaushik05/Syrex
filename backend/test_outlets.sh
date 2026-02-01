#!/bin/bash
# Test script for Outlet CRUD operations

BASE_URL="http://localhost:8080/api/v1/outlets"

echo "=== Testing Outlet CRUD Operations ==="
echo

# 1. Create a distributor outlet
echo "1. Creating a distributor outlet..."
DISTRIBUTOR_RESPONSE=$(curl -s -X POST "$BASE_URL" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Main Distributor",
    "outlet_type": "distributor",
    "phone": "9876543210",
    "email": "distributor@example.com",
    "address": "123 Main Street",
    "city": "Mumbai",
    "state": "Maharashtra",
    "pincode": "400001",
    "gst_number": "27AAAAA0000A1Z5",
    "pan_number": "AAAAA0000A",
    "brand_name": "Syrex Batteries"
  }')

DISTRIBUTOR_ID=$(echo "$DISTRIBUTOR_RESPONSE" | jq -r '.id')
echo "Created distributor with ID: $DISTRIBUTOR_ID"
echo "$DISTRIBUTOR_RESPONSE" | jq '.'
echo

# 2. Create a dealer outlet (child of distributor)
echo "2. Creating a dealer outlet..."
DEALER_RESPONSE=$(curl -s -X POST "$BASE_URL" \
  -H "Content-Type: application/json" \
  -d "{
    \"name\": \"City Dealer\",
    \"outlet_type\": \"dealer\",
    \"phone\": \"9876543211\",
    \"email\": \"dealer@example.com\",
    \"address\": \"456 Market Road\",
    \"city\": \"Pune\",
    \"state\": \"Maharashtra\",
    \"pincode\": \"411001\",
    \"parent_id\": \"$DISTRIBUTOR_ID\"
  }")

DEALER_ID=$(echo "$DEALER_RESPONSE" | jq -r '.id')
echo "Created dealer with ID: $DEALER_ID"
echo "$DEALER_RESPONSE" | jq '.'
echo

# 3. List all outlets
echo "3. Listing all outlets..."
curl -s -X GET "$BASE_URL" | jq '.'
echo

# 4. Get specific outlet
echo "4. Getting distributor details..."
curl -s -X GET "$BASE_URL/$DISTRIBUTOR_ID" | jq '.'
echo

# 5. Update outlet
echo "5. Updating dealer outlet..."
UPDATE_RESPONSE=$(curl -s -X PATCH "$BASE_URL/$DEALER_ID" \
  -H "Content-Type: application/json" \
  -d '{
    "phone": "9876543299",
    "sales_person_name": "John Doe",
    "sales_person_number": "9999999999"
  }')
echo "$UPDATE_RESPONSE" | jq '.'
echo

# 6. Test GST uniqueness constraint
echo "6. Testing GST uniqueness constraint (should fail)..."
DUPLICATE_GST=$(curl -s -X POST "$BASE_URL" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Duplicate GST Outlet",
    "outlet_type": "dealer",
    "phone": "9876543212",
    "gst_number": "27AAAAA0000A1Z5"
  }')
echo "$DUPLICATE_GST"
echo

# 7. Delete dealer outlet
echo "7. Deleting dealer outlet..."
curl -s -X DELETE "$BASE_URL/$DEALER_ID"
echo "Deleted dealer outlet"
echo

# 8. Verify deletion
echo "8. Verifying deletion (should return 404)..."
curl -s -X GET "$BASE_URL/$DEALER_ID"
echo
echo

echo "=== Test Complete ==="
