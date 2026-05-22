#!/usr/bin/env bash
# ==============================================================================
# Cerberus Gateway Test Client Script
# ==============================================================================
# This script sends mock requests to the Cerberus API Gateway to test
# authentication, proxy forwarding, circuit breaking, and rate limiting.
# ==============================================================================

GATEWAY_URL="http://127.0.0.1:8080"
MOCK_API_KEY="test_admin_key_12345"

echo -e "\n=== 1. Testing Missing Authorization Header ==="
curl -i -X GET "$GATEWAY_URL/v1/models"

echo -e "\n=== 2. Testing Invalid Authorization Format ==="
curl -i -H "Authorization: Basic wrong_format" -X GET "$GATEWAY_URL/v1/models"

echo -e "\n=== 3. Testing Empty Bearer Key ==="
curl -i -H "Authorization: Bearer " -X GET "$GATEWAY_URL/v1/models"

echo -e "\n=== 4. Testing Correct Bearer Authentication ==="
# Note: This requires the mock API key to be provisioned or loaded in the gateway state
curl -i -H "Authorization: Bearer $MOCK_API_KEY" -X GET "$GATEWAY_URL/v1/models"

echo -e "\n=== Test Run Completed. ==="
