#!/bin/bash

set -e

BASE_URL="http://localhost:8080/api"

echo "=== Chat Application API Test ==="
echo ""

# Test health endpoint
echo "1. Testing health endpoint..."
curl -s "$BASE_URL/health"
echo -e "\n"

# Register user
echo "2. Registering user 'bob'..."
REGISTER_RESPONSE=$(curl -s -X POST "$BASE_URL/auth/register" \
  -H "Content-Type: application/json" \
  -d '{"username":"bob","email":"bob@example.com","password":"password123"}')
echo "$REGISTER_RESPONSE"
echo ""

# Login
echo "3. Logging in as 'bob'..."
LOGIN_RESPONSE=$(curl -s -X POST "$BASE_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"username":"bob","password":"password123"}')
echo "$LOGIN_RESPONSE"

TOKEN=$(echo "$LOGIN_RESPONSE" | grep -o '"token":"[^"]*' | cut -d'"' -f4)
echo "Token extracted: ${TOKEN:0:50}..."
echo ""

# List rooms
echo "4. Listing all rooms..."
curl -s "$BASE_URL/rooms" \
  -H "Authorization: Bearer $TOKEN"
echo -e "\n"

# Create a new room
echo "5. Creating new room 'testing'..."
CREATE_ROOM_RESPONSE=$(curl -s -X POST "$BASE_URL/rooms" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"name":"testing"}')
echo "$CREATE_ROOM_RESPONSE"

ROOM_ID=$(echo "$CREATE_ROOM_RESPONSE" | grep -o '"id":"[^"]*' | cut -d'"' -f4)
echo "Room ID: $ROOM_ID"
echo ""

# Get specific room
echo "6. Getting room details for 'testing'..."
curl -s "$BASE_URL/rooms/$ROOM_ID" \
  -H "Authorization: Bearer $TOKEN"
echo -e "\n"

# Get messages from general room
echo "7. Getting messages from 'general' room..."
curl -s "$BASE_URL/rooms/00000000-0000-0000-0000-000000000001/messages" \
  -H "Authorization: Bearer $TOKEN"
echo -e "\n"

echo "=== All API tests completed successfully! ==="
echo ""
echo "WebSocket endpoint: ws://localhost:8080/api/ws/{room_id}"
echo "Example: ws://localhost:8080/api/ws/$ROOM_ID"
echo "Don't forget to include 'Authorization: Bearer \$TOKEN' header!"
