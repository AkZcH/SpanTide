# SpanTide Demo Script
# Sends realistic multi-service traces to SpanTide
# Run this while SpanTide is running: cargo run

$HOST_ADDR = "127.0.0.1"
$PORT = 4317

function Send-Span($json) {
    $udpClient = New-Object System.Net.Sockets.UdpClient
    $udpClient.Connect($HOST_ADDR, $PORT)
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($json)
    $udpClient.Send($bytes, $bytes.Length) | Out-Null
    $udpClient.Close()
}

Write-Host "Sending demo traces to SpanTide..." -ForegroundColor Cyan

# Trace 1 — successful user fetch
Write-Host "`nTrace 1: GET /users/42 (success)" -ForegroundColor Green
Send-Span '{"trace_id":"trace-001","span_id":"s1","parent_id":null,"service":"api-gateway","operation":"/users/42","started_at":"2024-01-01T00:00:00Z","duration_ms":312,"status":200}'
Start-Sleep -Milliseconds 200
Send-Span '{"trace_id":"trace-001","span_id":"s2","parent_id":"s1","service":"auth-service","operation":"verify_token","started_at":"2024-01-01T00:00:00Z","duration_ms":58,"status":200}'
Start-Sleep -Milliseconds 200
Send-Span '{"trace_id":"trace-001","span_id":"s3","parent_id":"s1","service":"user-service","operation":"fetch_user","started_at":"2024-01-01T00:00:00Z","duration_ms":201,"status":200}'
Start-Sleep -Milliseconds 200
Send-Span '{"trace_id":"trace-001","span_id":"s4","parent_id":"s3","service":"postgres","operation":"SELECT users","started_at":"2024-01-01T00:00:00Z","duration_ms":189,"status":200}'

Start-Sleep -Seconds 1

# Trace 2 — order with slow db query
Write-Host "Trace 2: POST /orders (slow db)" -ForegroundColor Yellow
Send-Span '{"trace_id":"trace-002","span_id":"s1","parent_id":null,"service":"api-gateway","operation":"/orders","started_at":"2024-01-01T00:00:00Z","duration_ms":850,"status":200}'
Start-Sleep -Milliseconds 200
Send-Span '{"trace_id":"trace-002","span_id":"s2","parent_id":"s1","service":"order-service","operation":"create_order","started_at":"2024-01-01T00:00:00Z","duration_ms":820,"status":200}'
Start-Sleep -Milliseconds 200
Send-Span '{"trace_id":"trace-002","span_id":"s3","parent_id":"s2","service":"postgres","operation":"INSERT orders","started_at":"2024-01-01T00:00:00Z","duration_ms":780,"status":200}'

Start-Sleep -Seconds 1

# Trace 3 — cache miss then error
Write-Host "Trace 3: GET /products (cache miss + error)" -ForegroundColor Red
Send-Span '{"trace_id":"trace-003","span_id":"s1","parent_id":null,"service":"api-gateway","operation":"/products","started_at":"2024-01-01T00:00:00Z","duration_ms":120,"status":500}'
Start-Sleep -Milliseconds 200
Send-Span '{"trace_id":"trace-003","span_id":"s2","parent_id":"s1","service":"cache","operation":"cache.get","started_at":"2024-01-01T00:00:00Z","duration_ms":8,"status":200}'
Start-Sleep -Milliseconds 200
Send-Span '{"trace_id":"trace-003","span_id":"s3","parent_id":"s1","service":"product-service","operation":"fetch_products","started_at":"2024-01-01T00:00:00Z","duration_ms":98,"status":500}'

Write-Host "`nDone! Check your SpanTide dashboard." -ForegroundColor Cyan