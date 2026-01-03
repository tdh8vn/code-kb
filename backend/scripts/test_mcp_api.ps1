# MCP API Test Script (PowerShell)
# Usage: .\test_mcp_api.ps1 -Token "pkt_xxx..."
#
# Example:
#   .\test_mcp_api.ps1 -Token "pkt_abc123..."
#   $env:MCP_TEST_TOKEN = "pkt_abc123..."; .\test_mcp_api.ps1

param(
    [string]$Token = $env:MCP_TEST_TOKEN,
    [string]$BaseUrl = "http://localhost:8080/api/mcp"
)

if (-not $Token) {
    Write-Host "Error: Project token is required" -ForegroundColor Red
    Write-Host "Usage: .\test_mcp_api.ps1 -Token 'pkt_xxx...'"
    Write-Host "   or: `$env:MCP_TEST_TOKEN = 'pkt_xxx...'; .\test_mcp_api.ps1"
    exit 1
}

Write-Host "==============================================" -ForegroundColor Cyan
Write-Host "MCP API Test Script" -ForegroundColor Cyan
Write-Host "==============================================" -ForegroundColor Cyan
Write-Host "Base URL: $BaseUrl"
Write-Host "Token: $($Token.Substring(0, [Math]::Min(20, $Token.Length)))..."
Write-Host ""

$Headers = @{
    "Content-Type" = "application/json"
    "Authorization" = "Bearer $Token"
}

$TestResults = @()

function Send-JsonRpc {
    param(
        [string]$Method,
        [object]$Params = $null,
        [int]$Id = 1
    )

    $Body = @{
        jsonrpc = "2.0"
        method = $Method
        id = $Id
    }

    if ($Params) {
        $Body.params = $Params
    }

    $JsonBody = $Body | ConvertTo-Json -Depth 10

    try {
        $Response = Invoke-RestMethod -Uri $BaseUrl -Method Post -Headers $Headers -Body $JsonBody
        return $Response
    }
    catch {
        Write-Host "Error: $_" -ForegroundColor Red
        return $null
    }
}

function Print-Result {
    param(
        [string]$TestName,
        [bool]$Success
    )

    if ($Success) {
        Write-Host "PASS" -ForegroundColor Green -NoNewline
        Write-Host ": $TestName"
    }
    else {
        Write-Host "FAIL" -ForegroundColor Red -NoNewline
        Write-Host ": $TestName"
    }

    $script:TestResults += @{Name = $TestName; Success = $Success}
}

# ============================================
# TEST 1: MCP Initialize
# ============================================
Write-Host ""
Write-Host "[TEST 1] MCP Initialize" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

$Response = Send-JsonRpc -Method "initialize" -Params @{
    protocolVersion = "2024-11-05"
    capabilities = @{}
    clientInfo = @{
        name = "powershell-test"
        version = "1.0.0"
    }
} -Id 1

$Response | ConvertTo-Json -Depth 5

$Success = $null -ne $Response.result.protocolVersion
Print-Result -TestName "Initialize" -Success $Success

# ============================================
# TEST 2: MCP Tools List
# ============================================
Write-Host ""
Write-Host "[TEST 2] MCP Tools List" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

$Response = Send-JsonRpc -Method "tools/list" -Id 2
$Response | ConvertTo-Json -Depth 5

$Success = $Response.result.tools.Count -gt 0
if ($Success) {
    Write-Host "Found $($Response.result.tools.Count) tools"
}
Print-Result -TestName "Tools List" -Success $Success

# ============================================
# TEST 3: MCP Ping
# ============================================
Write-Host ""
Write-Host "[TEST 3] MCP Ping" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

$Response = Send-JsonRpc -Method "ping" -Id 3
$Response | ConvertTo-Json -Depth 5

$Success = $Response.id -eq 3
Print-Result -TestName "Ping" -Success $Success

# ============================================
# TEST 4: Search - Simple Query
# ============================================
Write-Host ""
Write-Host "[TEST 4] Search - Simple Query" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

$Response = Send-JsonRpc -Method "tools/call" -Params @{
    name = "search"
    arguments = @{
        query = "User"
        limit = 5
    }
} -Id 4

if ($Response.result.content[0].text) {
    $SearchResult = $Response.result.content[0].text | ConvertFrom-Json
    Write-Host "Results count: $($SearchResult.results.Count)"
    Write-Host "Search summary: $($SearchResult.search_summary)"
    Write-Host ""
    Write-Host "Top 3 results:" -ForegroundColor Cyan
    $SearchResult.results | Select-Object -First 3 | ForEach-Object {
        Write-Host "  - $($_.qualified_name) [$($_.node_type)]"
    }
    $Success = $true
}
else {
    $Response | ConvertTo-Json -Depth 5
    $Success = $false
}
Print-Result -TestName "Search Simple" -Success $Success

# ============================================
# TEST 5: Search - With Node Types Filter
# ============================================
Write-Host ""
Write-Host "[TEST 5] Search - With Node Types Filter" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

$Response = Send-JsonRpc -Method "tools/call" -Params @{
    name = "search"
    arguments = @{
        query = "controller"
        node_types = @("Class")
        limit = 5
    }
} -Id 5

if ($Response.result.content[0].text) {
    $SearchResult = $Response.result.content[0].text | ConvertFrom-Json
    Write-Host "Results (Class only):"
    $SearchResult.results | Select-Object -First 3 | ForEach-Object {
        Write-Host "  - $($_.name) [$($_.node_type)]"
    }
    $Success = $true
}
else {
    $Response | ConvertTo-Json -Depth 5
    $Success = $false
}
Print-Result -TestName "Search with Node Types" -Success $Success

# ============================================
# TEST 6: Search - Include Code
# ============================================
Write-Host ""
Write-Host "[TEST 6] Search - Include Code" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

$Response = Send-JsonRpc -Method "tools/call" -Params @{
    name = "search"
    arguments = @{
        query = "getUsername"
        limit = 2
        include_code = $true
    }
} -Id 6

if ($Response.result.content[0].text) {
    $SearchResult = $Response.result.content[0].text | ConvertFrom-Json
    if ($SearchResult.results[0].source_code) {
        Write-Host "Source code included:" -ForegroundColor Green
        Write-Host $SearchResult.results[0].source_code.Substring(0, [Math]::Min(200, $SearchResult.results[0].source_code.Length))
        Write-Host "..."
    }
    else {
        Write-Host "No source code in results (storage may not be configured)"
    }
    $Success = $true
}
else {
    $Response | ConvertTo-Json -Depth 5
    $Success = $false
}
Print-Result -TestName "Search Include Code" -Success $Success

# ============================================
# TEST 7: Search - Vietnamese Query
# ============================================
Write-Host ""
Write-Host "[TEST 7] Search - Vietnamese Query" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

$Response = Send-JsonRpc -Method "tools/call" -Params @{
    name = "search"
    arguments = @{
        query = "lop nguoi dung"
        limit = 5
    }
} -Id 7

if ($Response.result.content[0].text) {
    $SearchResult = $Response.result.content[0].text | ConvertFrom-Json
    Write-Host "Search summary (Vietnamese): $($SearchResult.search_summary)"
    Write-Host "Results: $($SearchResult.results.Count)"
    $Success = $true
}
else {
    $Response | ConvertTo-Json -Depth 5
    $Success = $false
}
Print-Result -TestName "Search Vietnamese" -Success $Success

# ============================================
# TEST 8: Get Related Nodes
# ============================================
Write-Host ""
Write-Host "[TEST 8] Get Related Nodes" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

# First get a qualified_name from search
$SearchResponse = Send-JsonRpc -Method "tools/call" -Params @{
    name = "search"
    arguments = @{
        query = "UserController"
        limit = 1
    }
} -Id 80

$QualifiedName = $null
if ($SearchResponse.result.content[0].text) {
    $SearchResult = $SearchResponse.result.content[0].text | ConvertFrom-Json
    if ($SearchResult.results.Count -gt 0) {
        $QualifiedName = $SearchResult.results[0].qualified_name
    }
}

if ($QualifiedName) {
    Write-Host "Using qualified_name: $QualifiedName"

    $Response = Send-JsonRpc -Method "tools/call" -Params @{
        name = "get_related_nodes"
        arguments = @{
            qualified_name = $QualifiedName
            relationship_types = @("calls", "called_by")
            depth = 1
            limit = 10
        }
    } -Id 8

    if ($Response.result.content[0].text) {
        $RelatedResult = $Response.result.content[0].text | ConvertFrom-Json
        Write-Host "Node: $($RelatedResult.node.qualified_name)"
        Write-Host "Calls: $($RelatedResult.relationships.calls.Count)"
        Write-Host "Called by: $($RelatedResult.relationships.called_by.Count)"
        $Success = $true
    }
    else {
        $Response | ConvertTo-Json -Depth 5
        $Success = $false
    }
}
else {
    Write-Host "Could not find a node to test with"
    $Success = $false
}
Print-Result -TestName "Get Related Nodes" -Success $Success

# ============================================
# TEST 9: Unknown Method (Error Case)
# ============================================
Write-Host ""
Write-Host "[TEST 9] Unknown Method (Error Case)" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

$Response = Send-JsonRpc -Method "unknown/method" -Id 9
$Response | ConvertTo-Json -Depth 5

$Success = $Response.error.code -eq -32601
Print-Result -TestName "Unknown Method Error" -Success $Success

# ============================================
# TEST 10: No Token (Auth Error)
# ============================================
Write-Host ""
Write-Host "[TEST 10] No Token (Auth Error)" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

try {
    $NoAuthHeaders = @{"Content-Type" = "application/json"}
    $Body = @{jsonrpc = "2.0"; method = "ping"; id = 10} | ConvertTo-Json
    $Response = Invoke-WebRequest -Uri $BaseUrl -Method Post -Headers $NoAuthHeaders -Body $Body -ErrorAction Stop
    Write-Host "HTTP Status: $($Response.StatusCode)"
    $Success = $false
}
catch {
    $StatusCode = $_.Exception.Response.StatusCode.Value__
    Write-Host "HTTP Status: $StatusCode"
    $Success = $StatusCode -ge 400 -and $StatusCode -lt 500
}
Print-Result -TestName "No Token Auth Error" -Success $Success

# ============================================
# TEST 11: Invalid Token (Auth Error)
# ============================================
Write-Host ""
Write-Host "[TEST 11] Invalid Token (Auth Error)" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

try {
    $InvalidHeaders = @{
        "Content-Type" = "application/json"
        "Authorization" = "Bearer pkt_invalid_token_12345"
    }
    $Body = @{jsonrpc = "2.0"; method = "ping"; id = 11} | ConvertTo-Json
    $Response = Invoke-WebRequest -Uri $BaseUrl -Method Post -Headers $InvalidHeaders -Body $Body -ErrorAction Stop
    Write-Host "HTTP Status: $($Response.StatusCode)"
    $Success = $false
}
catch {
    $StatusCode = $_.Exception.Response.StatusCode.Value__
    Write-Host "HTTP Status: $StatusCode"
    $Success = $StatusCode -ge 400 -and $StatusCode -lt 500
}
Print-Result -TestName "Invalid Token Auth Error" -Success $Success

# ============================================
# TEST 12: REST API /tools endpoint
# ============================================
Write-Host ""
Write-Host "[TEST 12] REST API /tools endpoint" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

try {
    $Response = Invoke-RestMethod -Uri "$BaseUrl/tools" -Method Get -Headers $Headers
    $Response | ConvertTo-Json -Depth 3
    $Success = $Response.tools.Count -gt 0
}
catch {
    Write-Host "Error: $_" -ForegroundColor Red
    $Success = $false
}
Print-Result -TestName "REST API /tools" -Success $Success

# ============================================
# TEST 13: REST API /search endpoint
# ============================================
Write-Host ""
Write-Host "[TEST 13] REST API /search endpoint" -ForegroundColor Yellow
Write-Host "----------------------------------------------"

try {
    $Body = @{query = "User"; limit = 3} | ConvertTo-Json
    $Response = Invoke-RestMethod -Uri "$BaseUrl/search" -Method Post -Headers $Headers -Body $Body
    Write-Host "Results: $($Response.results.Count)"
    $Response.results | Select-Object -First 2 | ForEach-Object {
        Write-Host "  - $($_.qualified_name)"
    }
    $Success = $null -ne $Response.results
}
catch {
    Write-Host "Error: $_" -ForegroundColor Red
    $Success = $false
}
Print-Result -TestName "REST API /search" -Success $Success

# ============================================
# SUMMARY
# ============================================
Write-Host ""
Write-Host "==============================================" -ForegroundColor Cyan
Write-Host "Test Summary" -ForegroundColor Cyan
Write-Host "==============================================" -ForegroundColor Cyan

$Passed = ($TestResults | Where-Object { $_.Success }).Count
$Failed = ($TestResults | Where-Object { -not $_.Success }).Count
$Total = $TestResults.Count

Write-Host "Total: $Total | " -NoNewline
Write-Host "Passed: $Passed" -ForegroundColor Green -NoNewline
Write-Host " | " -NoNewline
Write-Host "Failed: $Failed" -ForegroundColor Red
Write-Host ""

if ($Failed -gt 0) {
    Write-Host "Failed tests:" -ForegroundColor Red
    $TestResults | Where-Object { -not $_.Success } | ForEach-Object {
        Write-Host "  - $($_.Name)" -ForegroundColor Red
    }
}
