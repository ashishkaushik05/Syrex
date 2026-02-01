#!/bin/bash
set -e


cd backend

echo "Building backend..."
cargo build --quiet

echo "Starting backend..."
cargo run --quiet > backend.log 2>&1 &
SERVER_PID=$!
echo "Server PID: $SERVER_PID"

cleanup() {
    echo "Stopping server..."
    kill $SERVER_PID || true
    cat backend.log
}
trap cleanup EXIT

# Wait for health check
echo "Waiting for server..."
for i in {1..30}; do
    if curl -s http://localhost:8080/health | grep -q "healthy"; then
        echo "Server is up!"
        break
    fi
    sleep 1
done

# 1. Create Product
echo "Creating Product..."
PRODUCT_RES=$(curl -s -X POST http://localhost:8080/api/v1/products \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Verification Battery",
    "category": "floating",
    "base_price": 5000,
    "tax_percentage": 18,
    "threshold": 10,
    "warning_percentage": 50,
    "danger_percentage": 20,
    "brand_name": "Syrex",
    "warranty_months": 12,
    "grace_months": 1
  }')

echo "Product Response: $PRODUCT_RES"
PRODUCT_ID=$(echo $PRODUCT_RES | jq -r '.id')

if [ "$PRODUCT_ID" == "null" ]; then
    echo "Failed to create product"
    exit 1
fi

# 2. Create Asset
echo "Creating Asset for Product $PRODUCT_ID..."
ASSET_RES=$(curl -s -X POST http://localhost:8080/api/v1/assets \
  -H "Content-Type: application/json" \
  -d "{
    \"product_id\": \"$PRODUCT_ID\",
    \"serial_number\": \"VERIFY-$(date +%s)\"
  }")

echo "Asset Response: $ASSET_RES"
ASSET_ID=$(echo $ASSET_RES | jq -r '.id')
SERIAL=$(echo $ASSET_RES | jq -r '.serial_number')

if [ "$ASSET_ID" == "null" ]; then
    echo "Failed to create asset"
    exit 1
fi

# 3. Transfer Asset
TARGET_OUTLET_ID="123e4567-e89b-12d3-a456-426614174000"
echo "Transferring Asset $ASSET_ID..."
TRANSFER_RES=$(curl -s -X POST http://localhost:8080/api/v1/assets/$ASSET_ID/transfer \
  -H "Content-Type: application/json" \
  -d "{
    \"to_outlet_id\": \"$TARGET_OUTLET_ID\",
    \"note\": \"Verification Transfer\"
  }")

echo "Transfer Response: $TRANSFER_RES"

# 4. Verify Transfer
echo "Verifying Asset State..."
GET_RES=$(curl -s http://localhost:8080/api/v1/assets/$SERIAL)
echo "Get Asset: $GET_RES"

OUTLET_CHECK=$(echo $GET_RES | jq -r '.current_outlet_id')
if [ "$OUTLET_CHECK" == "$TARGET_OUTLET_ID" ]; then
    echo "SUCCESS: Asset transferred to correct outlet."
else
    echo "FAILURE: Asset outlet mismatch. Expected $TARGET_OUTLET_ID, got $OUTLET_CHECK"
    exit 1
fi

echo "Verification Complete."
