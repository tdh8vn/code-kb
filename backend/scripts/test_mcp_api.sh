#!/bin/bash
# MCP API Test Script
# Usage: ./test_mcp_api.sh <PROJECT_TOKEN>
#
# Example:
#   ./test_mcp_api.sh pkt_abc123...

set -e

# Configuration
BASE_URL="${MCP_TEST_URL:-http://localhost:8080/api/mcp}"
TOKEN="${1:-$MCP_TEST_TOKEN}"

if [ -z "$TOKEN" ]; then
    echo "Error: Project token is required"
    echo "Usage: ./test_mcp_api.sh <PROJECT_TOKEN>"
    echo "   or: export MCP_TEST_TOKEN=pkt_xxx && ./test_mcp_api.sh"
    exit 1
fi

echo "=============================================="
echo "MCP API Test Script"
echo "=============================================="
echo "Base URL: $BASE_URL"
echo "Token: ${TOKEN:0:20}..."
echo ""

# Color codes
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Helper function to print test result
print_result() {
    local test_name="$1"
    local status="$2"
    if [ "$status" -eq 0 ]; then
        echo -e "${GREEN}✓ PASS${NC}: $test_name"
    else
        echo -e "${RED}✗ FAIL${NC}: $test_name"
    fi
}

# ============================================
# TEST 1: MCP Initialize
# ============================================
echo ""
echo -e "${YELLOW}[TEST 1] MCP Initialize${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {
                "name": "curl-test",
                "version": "1.0.0"
            }
        },
        "id": 1
    }')

echo "$RESPONSE" | jq .

# Verify response
if echo "$RESPONSE" | jq -e '.result.protocolVersion' > /dev/null 2>&1; then
    print_result "Initialize" 0
else
    print_result "Initialize" 1
fi

# ============================================
# TEST 2: MCP Tools List
# ============================================
echo ""
echo -e "${YELLOW}[TEST 2] MCP Tools List${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "tools/list",
        "id": 2
    }')

echo "$RESPONSE" | jq .

# Verify response has tools array
if echo "$RESPONSE" | jq -e '.result.tools | length > 0' > /dev/null 2>&1; then
    TOOLS_COUNT=$(echo "$RESPONSE" | jq '.result.tools | length')
    echo "Found $TOOLS_COUNT tools"
    print_result "Tools List" 0
else
    print_result "Tools List" 1
fi

# ============================================
# TEST 3: MCP Ping
# ============================================
echo ""
echo -e "${YELLOW}[TEST 3] MCP Ping${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "ping",
        "id": 3
    }')

echo "$RESPONSE" | jq .

if echo "$RESPONSE" | jq -e '.id == 3' > /dev/null 2>&1; then
    print_result "Ping" 0
else
    print_result "Ping" 1
fi

# ============================================
# TEST 4: Search - Simple Query
# ============================================
echo ""
echo -e "${YELLOW}[TEST 4] Search - Simple Query${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "tools/call",
        "params": {
            "name": "search",
            "arguments": {
                "query": "User",
                "limit": 5
            }
        },
        "id": 4
    }')

echo "$RESPONSE" | jq .

if echo "$RESPONSE" | jq -e '.result.content[0].text' > /dev/null 2>&1; then
    # Parse the inner JSON
    INNER=$(echo "$RESPONSE" | jq -r '.result.content[0].text')
    echo ""
    echo "Parsed search results:"
    echo "$INNER" | jq '.results[:3]' 2>/dev/null || echo "$INNER"
    print_result "Search Simple" 0
else
    print_result "Search Simple" 1
fi

# ============================================
# TEST 5: Search - With Node Types Filter
# ============================================
echo ""
echo -e "${YELLOW}[TEST 5] Search - With Node Types Filter${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "tools/call",
        "params": {
            "name": "search",
            "arguments": {
                "query": "controller",
                "node_types": ["Class"],
                "limit": 5
            }
        },
        "id": 5
    }')

echo "$RESPONSE" | jq '.result.content[0].text' -r 2>/dev/null | jq . 2>/dev/null || echo "$RESPONSE" | jq .

if echo "$RESPONSE" | jq -e '.result.content[0].text' > /dev/null 2>&1; then
    print_result "Search with Node Types" 0
else
    print_result "Search with Node Types" 1
fi

# ============================================
# TEST 6: Search - Include Code
# ============================================
echo ""
echo -e "${YELLOW}[TEST 6] Search - Include Code${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "tools/call",
        "params": {
            "name": "search",
            "arguments": {
                "query": "getUsername",
                "limit": 2,
                "include_code": true
            }
        },
        "id": 6
    }')

INNER=$(echo "$RESPONSE" | jq -r '.result.content[0].text' 2>/dev/null)
if [ -n "$INNER" ] && [ "$INNER" != "null" ]; then
    echo "$INNER" | jq '.results[0]' 2>/dev/null || echo "$INNER"
    print_result "Search Include Code" 0
else
    echo "$RESPONSE" | jq .
    print_result "Search Include Code" 1
fi

# ============================================
# TEST 7: Search - Vietnamese Query
# ============================================
echo ""
echo -e "${YELLOW}[TEST 7] Search - Vietnamese Query${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "tools/call",
        "params": {
            "name": "search",
            "arguments": {
                "query": "lớp người dùng",
                "limit": 5
            }
        },
        "id": 7
    }')

INNER=$(echo "$RESPONSE" | jq -r '.result.content[0].text' 2>/dev/null)
if [ -n "$INNER" ] && [ "$INNER" != "null" ]; then
    echo "$INNER" | jq '.search_summary' 2>/dev/null || echo "$INNER" | head -20
    print_result "Search Vietnamese" 0
else
    echo "$RESPONSE" | jq .
    print_result "Search Vietnamese" 1
fi

# ============================================
# TEST 8: Get Related Nodes
# ============================================
echo ""
echo -e "${YELLOW}[TEST 8] Get Related Nodes${NC}"
echo "----------------------------------------------"

# First get a qualified_name from search
SEARCH_RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "tools/call",
        "params": {
            "name": "search",
            "arguments": {
                "query": "UserController",
                "limit": 1
            }
        },
        "id": 80
    }')

QUALIFIED_NAME=$(echo "$SEARCH_RESPONSE" | jq -r '.result.content[0].text' 2>/dev/null | jq -r '.results[0].qualified_name' 2>/dev/null)

if [ -n "$QUALIFIED_NAME" ] && [ "$QUALIFIED_NAME" != "null" ]; then
    echo "Using qualified_name: $QUALIFIED_NAME"

    RESPONSE=$(curl -s -X POST "$BASE_URL" \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $TOKEN" \
        -d "{
            \"jsonrpc\": \"2.0\",
            \"method\": \"tools/call\",
            \"params\": {
                \"name\": \"get_related_nodes\",
                \"arguments\": {
                    \"qualified_name\": \"$QUALIFIED_NAME\",
                    \"relationship_types\": [\"calls\", \"called_by\"],
                    \"depth\": 1,
                    \"limit\": 10
                }
            },
            \"id\": 8
        }")

    echo "$RESPONSE" | jq -r '.result.content[0].text' 2>/dev/null | jq . 2>/dev/null || echo "$RESPONSE" | jq .
    print_result "Get Related Nodes" 0
else
    echo "Could not find a node to test with"
    print_result "Get Related Nodes" 1
fi

# ============================================
# TEST 9: Unknown Method (Error Case)
# ============================================
echo ""
echo -e "${YELLOW}[TEST 9] Unknown Method (Error Case)${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "jsonrpc": "2.0",
        "method": "unknown/method",
        "id": 9
    }')

echo "$RESPONSE" | jq .

if echo "$RESPONSE" | jq -e '.error.code == -32601' > /dev/null 2>&1; then
    print_result "Unknown Method Error" 0
else
    print_result "Unknown Method Error" 1
fi

# ============================================
# TEST 10: No Token (Auth Error)
# ============================================
echo ""
echo -e "${YELLOW}[TEST 10] No Token (Auth Error)${NC}"
echo "----------------------------------------------"

HTTP_STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -d '{
        "jsonrpc": "2.0",
        "method": "ping",
        "id": 10
    }')

echo "HTTP Status: $HTTP_STATUS"

if [ "$HTTP_STATUS" -ge 400 ] && [ "$HTTP_STATUS" -lt 500 ]; then
    print_result "No Token Auth Error" 0
else
    print_result "No Token Auth Error" 1
fi

# ============================================
# TEST 11: Invalid Token (Auth Error)
# ============================================
echo ""
echo -e "${YELLOW}[TEST 11] Invalid Token (Auth Error)${NC}"
echo "----------------------------------------------"

HTTP_STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X POST "$BASE_URL" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer pkt_invalid_token_12345" \
    -d '{
        "jsonrpc": "2.0",
        "method": "ping",
        "id": 11
    }')

echo "HTTP Status: $HTTP_STATUS"

if [ "$HTTP_STATUS" -ge 400 ] && [ "$HTTP_STATUS" -lt 500 ]; then
    print_result "Invalid Token Auth Error" 0
else
    print_result "Invalid Token Auth Error" 1
fi

# ============================================
# TEST 12: REST API /tools endpoint
# ============================================
echo ""
echo -e "${YELLOW}[TEST 12] REST API /tools endpoint${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X GET "$BASE_URL/tools" \
    -H "Authorization: Bearer $TOKEN")

echo "$RESPONSE" | jq .

if echo "$RESPONSE" | jq -e '.tools | length > 0' > /dev/null 2>&1; then
    print_result "REST API /tools" 0
else
    print_result "REST API /tools" 1
fi

# ============================================
# TEST 13: REST API /search endpoint
# ============================================
echo ""
echo -e "${YELLOW}[TEST 13] REST API /search endpoint${NC}"
echo "----------------------------------------------"

RESPONSE=$(curl -s -X POST "$BASE_URL/search" \
    -H "Content-Type: application/json" \
    -H "Authorization: Bearer $TOKEN" \
    -d '{
        "query": "User",
        "limit": 3
    }')

echo "$RESPONSE" | jq '.results[:2]' 2>/dev/null || echo "$RESPONSE" | jq .

if echo "$RESPONSE" | jq -e '.results' > /dev/null 2>&1; then
    print_result "REST API /search" 0
else
    print_result "REST API /search" 1
fi

# ============================================
# SUMMARY
# ============================================
echo ""
echo "=============================================="
echo "Test Summary"
echo "=============================================="
echo "All tests completed. Review results above."
echo ""
