#!/bin/bash
set -e

echo "=== S3/MinIO Asset Upload Verification ==="
echo

# 1. Login
echo "1. Logging in..."
COOKIE=$(curl -s -c - -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username": "admin", "password": "admin123"}' | grep session_id | awk '{print $NF}')

if [ -z "$COOKIE" ]; then
  echo "❌ Login failed"
  exit 1
fi
echo "✅ Login successful"
echo

# 2. Create a product first
echo "2. Creating test product..."
PRODUCT_RESPONSE=$(curl -s -X POST http://localhost:8080/products \
  -H "Content-Type: application/json" \
  -H "Cookie: session_id=$COOKIE" \
  -d '{
    "name": "Test Battery with Image",
    "category": "inverter_battery",
    "base_price": 10000,
    "tax_percentage": 18,
    "warranty_months": 24,
    "grace_months": 3,
    "threshold": 5
  }')

PRODUCT_ID=$(echo $PRODUCT_RESPONSE | grep -o '"id":"[^"]*"' | cut -d'"' -f4)

if [ -z "$PRODUCT_ID" ]; then
  echo "❌ Product creation failed"
  echo "Response: $PRODUCT_RESPONSE"
  exit 1
fi
echo "✅ Product created: $PRODUCT_ID"
echo

# 3. Create a test image
echo "3. Creating test image..."
convert -size 200x200 xc:blue -pointsize 30 -fill white -gravity center \
  -annotate +0+0 "Test\nBattery" /tmp/test_battery.jpg 2>/dev/null || \
  echo "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==" | base64 -d > /tmp/test_battery.jpg

echo "✅ Test image created"
echo

# 4. Create asset with image upload
echo "4. Creating asset with image upload..."
ASSET_RESPONSE=$(curl -s -X POST http://localhost:8080/assets \
  -H "Cookie: session_id=$COOKIE" \
  -F "product_id=$PRODUCT_ID" \
  -F "serial_number=TEST-S3-$(date +%s)" \
  -F "image=@/tmp/test_battery.jpg")

echo "Asset Response: $ASSET_RESPONSE"
echo

# 5. Check if attachments field is populated
ATTACHMENTS=$(echo $ASSET_RESPONSE | grep -o '"attachments":\[.*\]')

if [ -z "$ATTACHMENTS" ]; then
  echo "❌ No attachments found in response"
  exit 1
fi

echo "✅ Attachments found: $ATTACHMENTS"
echo

# 6. Extract URL and verify it's accessible
IMAGE_URL=$(echo $ASSET_RESPONSE | grep -o 'http://[^"]*' | head -1)

if [ -z "$IMAGE_URL" ]; then
  echo "❌ No image URL found"
  exit 1
fi

echo "Image URL: $IMAGE_URL"
echo

# 7. Try to download the image
echo "7. Verifying image is accessible..."
HTTP_CODE=$(curl -s -o /dev/null -w "%{http_code}" "$IMAGE_URL")

if [ "$HTTP_CODE" = "200" ]; then
  echo "✅ Image is accessible (HTTP $HTTP_CODE)"
else
  echo "❌ Image not accessible (HTTP $HTTP_CODE)"
  exit 1
fi

echo
echo "=== ✅ All S3/MinIO tests passed! ==="
echo
echo "Summary:"
echo "- Product created: $PRODUCT_ID"
echo "- Asset created with image"
echo "- Image uploaded to MinIO"
echo "- Image URL: $IMAGE_URL"
echo "- Image is publicly accessible"
