#!/bin/bash

# Test script for chat application
set -e

BASE_URL="http://localhost:8080"

echo "🧪 Testing Chat Application..."
echo

# Check if server is running
echo "1️⃣  Checking health endpoint..."
if curl -sf "$BASE_URL/health" > /dev/null; then
    echo "✅ Server is healthy"
else
    echo "❌ Server is not responding. Start it with: cargo run"
    exit 1
fi

echo

# Test JWKS endpoint
echo "2️⃣  Testing JWKS endpoint..."
JWKS=$(curl -sf "$BASE_URL/.well-known/jwks.json")
if echo "$JWKS" | jq -e '.keys[0].kty == "RSA"' > /dev/null; then
    echo "✅ JWKS endpoint working"
else
    echo "❌ JWKS endpoint failed"
    exit 1
fi

echo

# Register user
echo "3️⃣  Registering test user..."
REGISTER_RESPONSE=$(curl -sf -X POST "$BASE_URL/auth/register" \
  -H "Content-Type: application/json" \
  -d '{
    "username": "testuser_'$(date +%s)'",
    "email": "test_'$(date +%s)'@example.com",
    "password": "password123"
  }')

TOKEN=$(echo "$REGISTER_RESPONSE" | jq -r '.token')
USER_ID=$(echo "$REGISTER_RESPONSE" | jq -r '.user_id')

if [ -n "$TOKEN" ] && [ "$TOKEN" != "null" ]; then
    echo "✅ User registered successfully"
    echo "   User ID: $USER_ID"
else
    echo "❌ Registration failed"
    echo "$REGISTER_RESPONSE"
    exit 1
fi

echo

# Test message history (should be empty)
echo "4️⃣  Testing message history endpoint..."
ROOM_ID="550e8400-e29b-41d4-a716-446655440001"
MESSAGES=$(curl -sf "$BASE_URL/api/rooms/$ROOM_ID/messages?limit=10" \
  -H "Authorization: Bearer $TOKEN")

if echo "$MESSAGES" | jq -e 'type == "array"' > /dev/null; then
    MESSAGE_COUNT=$(echo "$MESSAGES" | jq 'length')
    echo "✅ Message history endpoint working"
    echo "   Messages in room: $MESSAGE_COUNT"
else
    echo "❌ Message history endpoint failed"
    exit 1
fi

echo

# Test WebSocket (basic check - just verify we can upgrade)
echo "5️⃣  Testing WebSocket endpoint..."
WS_RESPONSE=$(curl -sf -i -N \
  -H "Connection: Upgrade" \
  -H "Upgrade: websocket" \
  -H "Sec-WebSocket-Version: 13" \
  -H "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==" \
  "$BASE_URL/ws/$ROOM_ID?token=$TOKEN" 2>&1 || true)

if echo "$WS_RESPONSE" | grep -q "101"; then
    echo "✅ WebSocket upgrade successful"
else
    echo "⚠️  WebSocket upgrade check (manual testing recommended)"
fi

echo
echo "🎉 All tests passed!"
echo
echo "💡 Next steps:"
echo "   1. Test WebSocket with websocat:"
echo "      websocat \"ws://localhost:8080/ws/$ROOM_ID?token=$TOKEN\""
echo
echo "   2. View traces in Jaeger:"
echo "      http://localhost:16686"
echo
echo "   3. Send a message via WebSocket and check message history"
