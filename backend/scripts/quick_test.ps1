$Headers = @{
    "Content-Type" = "application/json"
    "Authorization" = "Bearer pkt_ea690f00c33740a88b18e4caf6e7645527b14a1c0a034b86b9545c80fb79980a"
}

$Body = @{
    jsonrpc = "2.0"
    method = "tools/call"
    params = @{
        name = "search"
        arguments = @{
            query = "User"
            limit = 2
        }
    }
    id = 1
} | ConvertTo-Json -Depth 5

$response = Invoke-RestMethod -Uri "http://localhost:8080/api/mcp" -Method Post -Headers $Headers -Body $Body
$content = $response.result.content[0].text | ConvertFrom-Json

Write-Host "=== file_path values ==="
$content.results | ForEach-Object {
    Write-Host "  - $($_.file_path)"
}
