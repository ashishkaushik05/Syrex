#!/bin/bash
set -e

# Base URL
API_URL="http://localhost:8080/api/v1"

# Login as Admin
echo "Logging in as Admin..."
LOGIN_RES=$(curl -s -X POST $API_URL/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email": "test.admin@example.com", "password": "password123"}')

TOKEN=$(echo $LOGIN_RES | jq -r '.token')

if [ "$TOKEN" == "null" ] || [ -z "$TOKEN" ]; then
  echo "Login failed. Response: $LOGIN_RES"
  exit 1
fi

echo "Logged in. Token acquired."

# Cleanup old org if exists (any Company type)
echo "Checking for existing Company org..."
LIST_RES=$(curl -s -X GET "$API_URL/orgs?org_type=company&include_deleted=true" \
  -H "Authorization: Bearer $TOKEN")

# Extract ID of the first company found (if any) using node
OLD_ID=$(echo $LIST_RES | node -e "
  const input = fs.readFileSync(0, 'utf-8');
  try {
    const json = JSON.parse(input);
    if (json.data && json.data.length > 0) {
      console.log(json.data[0].id);
    }
  } catch (e) {}
")

if [ ! -z "$OLD_ID" ]; then
  echo "Found existing Company org: $OLD_ID. Deleting..."
  DEL_RES=$(curl -s -X DELETE "$API_URL/orgs/$OLD_ID" \
    -H "Authorization: Bearer $TOKEN")
  echo "Delete response: $DEL_RES"
else
  echo "No existing Company found."
fi

# ---------------------------------------------------
echo "---------------------------------------------------"
echo "1. Creating Org 'Hierarchy Test Corp'..."
CREATE_RES=$(curl -s -X POST $API_URL/orgs \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Hierarchy Test Corp",
    "type": "company",
    "slug": "hierarchy-test-corp"
  }')

echo "created response: $CREATE_RES"

ORG_ID=$(echo $CREATE_RES | jq -r '.id')

if [ "$ORG_ID" == "null" ] || [ -z "$ORG_ID" ]; then
    echo "Failed to create org. Response: $CREATE_RES"
    exit 1
fi

echo "Created Org ID: $ORG_ID"

# 2. Try to activate without manager (Should Fail)
echo "---------------------------------------------------"
echo "2. Attempting to activate without manager (Expect Failure)..."
HTTP_CODE=$(curl -s -o /dev/null -w "%{http_code}" -X PATCH $API_URL/orgs/$ORG_ID \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"status": "active"}')

if [ "$HTTP_CODE" -eq 400 ]; then
  echo "SUCCESS: Activation failed with 400 as expected."
else
  echo "FAILURE: Expected 400, got $HTTP_CODE"
  # We continue to try to assign manager
fi

# 3. Assign a manager (Use test.manager@example.com ID)
# From seed: 00000000-0000-0000-0000-000000000002
MANAGER_ID="00000000-0000-0000-0000-000000000002"

echo "---------------------------------------------------"
echo "3. Assigning manager ($MANAGER_ID)..."
UPDATE_RES=$(curl -s -X PATCH $API_URL/orgs/$ORG_ID \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d "{\"manager_id\": \"$MANAGER_ID\"}")

echo "Manager assigned."

# 4. Activate Org (Should Success)
echo "---------------------------------------------------"
echo "4. Activating Org..."
ACTIVATE_RES=$(curl -s -w "\n%{http_code}" -X PATCH $API_URL/orgs/$ORG_ID \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"status": "active"}')

HTTP_CODE=$(echo "$ACTIVATE_RES" | tail -n1)
BODY=$(echo "$ACTIVATE_RES" | head -n -1)

if [ "$HTTP_CODE" -eq 200 ]; then
  echo "SUCCESS: Org activated."
else
  echo "FAILURE: Could not activate org. Code: $HTTP_CODE"
  echo "Body: $BODY"
fi

# 5. Get Hierarchy (Verify manager details)
echo "---------------------------------------------------"
echo "5. Fetching Hierarchy via GET /orgs/$ORG_ID/hierarchy..."
HIERARCHY=$(curl -s -X GET $API_URL/orgs/$ORG_ID/hierarchy \
  -H "Authorization: Bearer $TOKEN")

echo "Hierarchy Response:"
echo "$HIERARCHY" | jq .

# Check if manager email is present in response
if echo "$HIERARCHY" | grep -q "test.manager@example.com"; then
  echo "---------------------------------------------------"
  echo "VERIFICATION PASSED: Manager details found in hierarchy."
else
  echo "---------------------------------------------------"
  echo "VERIFICATION FAILED: Manager details NOT found."
  exit 1
fi

# Cleanup (Optional)
# curl -X DELETE ...
