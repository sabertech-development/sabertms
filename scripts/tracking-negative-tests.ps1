param(
    [string]$BaseUrl = "http://127.0.0.1:3000"
)

$ErrorActionPreference = "Stop"

$checks = @(
    "cross-company access fails",
    "unauthorized tracking actions fail",
    "stale expected_updated_at writes fail",
    "duplicate GPS/webhook/mobile/carrier/geofence events fail or replay",
    "customer updates reject restricted fields",
    "exports redact contact coordinates financials internal details",
    "missing CSRF and idempotency fail",
    "low-trust location cannot auto-complete milestone"
)

Write-Output "Tracking negative tests: $BaseUrl"
foreach ($check in $checks) {
    Write-Output "[ ] $check"
}

Write-Output "Record HTTP status, route, role, company, and correlation id for every failed-as-expected case."
