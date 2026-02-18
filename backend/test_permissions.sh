#!/bin/bash
set -e

echo "Logging in as admin@syrex.com..."
LOGIN_RESPONSE=$(curl -s -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email": "admin@syrex.com", "password": "password123"}' -v 2>&1)

# Extract cookie (syrex_session)
COOKIE=$(echo "$LOGIN_RESPONSE" | grep -i "set-cookie: syrex_session=" | sed 's/.*syrex_session=\([^;]*\).*/syrex_session=\1/')

if [ -z "$COOKIE" ]; then
  echo "Login failed! Response:"
  echo "$LOGIN_RESPONSE"
  exit 1
fi

echo "Login successful. Cookie obtained."

echo -e "\n1. Testing /api/v1/orgs (List Organizations)"
curl -s -o /dev/null -w "%{http_code}" -X GET http://localhost:8080/api/v1/orgs \
  -H "Cookie: $COOKIE" | grep 200 && echo " SUCCESS: /api/v1/orgs returned 200" || echo " FAILURE: /api/v1/orgs did not return 200"

echo -e "\n2. Testing /api/v1/outlets (List Outlets)"
curl -s -o /dev/null -w "%{http_code}" -X GET http://localhost:8080/api/v1/outlets \
  -H "Cookie: $COOKIE" | grep 200 && echo " SUCCESS: /api/v1/outlets returned 200" || echo " FAILURE: /api/v1/outlets did not return 200"

echo -e "\n3. Testing /api/v1/auth/me (Get profile)"
curl -s http://localhost:8080/api/v1/auth/me \
  -H "Cookie: $COOKIE" | grep -q "admin@syrex.com" && echo " SUCCESS: /api/v1/auth/me returned user profile" || echo " FAILURE: /api/v1/auth/me failed"

echo -e "\n4. Testing /api/v1/orgs/{id} (Specific Org)"
# Get first org ID from seed
ORG_ID="90000000-0000-0000-0000-000000000001" # Syrex Corp from seed.rs
curl -s -o /dev/null -w "%{http_code}" -X GET "http://localhost:8080/api/v1/orgs/$ORG_ID" \
  -H "Cookie: $COOKIE" | grep 200 && echo " SUCCESS: /api/v1/orgs/$ORG_ID returned 200" || echo " FAILURE: /api/v1/orgs/$ORG_ID did not return 200"
