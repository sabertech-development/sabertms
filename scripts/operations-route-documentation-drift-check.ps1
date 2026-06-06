$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$backendPath = Join-Path $repoRoot "backend/src/api/operations.rs"
$routeDocsPath = Join-Path $repoRoot "apiroutes.md"

if (-not (Test-Path -LiteralPath $backendPath)) {
    throw "Operations route documentation drift check failed. Missing backend source: $backendPath"
}

if (-not (Test-Path -LiteralPath $routeDocsPath)) {
    throw "Operations route documentation drift check failed. Missing route documentation: $routeDocsPath"
}

$backendSource = Get-Content -LiteralPath $backendPath -Raw
$routeDocs = Get-Content -LiteralPath $routeDocsPath -Raw

$implementedRoutes = @(
    @{ method = "GET"; path = "/api/operations/command-center"; route_family = "command_center"; planned_status = "required"; implemented_status = "implemented"; source_token = "OPERATIONS_COMMAND_CENTER_ROUTE" },
    @{ method = "GET"; path = "/api/operations/exceptions"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_exceptions" },
    @{ method = "POST"; path = "/api/operations/exceptions"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = "create_operations_exception" },
    @{ method = "PATCH"; path = "/api/operations/exceptions/:exception_id"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/exceptions/:exception_id"' },
    @{ method = "POST"; path = "/api/operations/exceptions/:exception_id/assign"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/exceptions/:exception_id/assign"' },
    @{ method = "POST"; path = "/api/operations/exceptions/:exception_id/escalate"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/exceptions/:exception_id/escalate"' },
    @{ method = "POST"; path = "/api/operations/exceptions/:exception_id/resolve"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/exceptions/:exception_id/resolve"' },
    @{ method = "POST"; path = "/api/operations/exceptions/:exception_id/reopen"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/exceptions/:exception_id/reopen"' },
    @{ method = "POST"; path = "/api/operations/exceptions/:exception_id/suppress"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/exceptions/:exception_id/suppress"' },
    @{ method = "POST"; path = "/api/operations/exceptions/:exception_id/close"; route_family = "exceptions"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/exceptions/:exception_id/close"' },
    @{ method = "GET"; path = "/api/operations/preferences"; route_family = "preferences"; planned_status = "required"; implemented_status = "implemented"; source_token = "OPERATIONS_PREFERENCES_ROUTE" },
    @{ method = "PUT"; path = "/api/operations/preferences"; route_family = "preferences"; planned_status = "required"; implemented_status = "implemented"; source_token = "put_operations_preferences" },
    @{ method = "GET"; path = "/api/operations/saved-views"; route_family = "saved_views"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_saved_views" },
    @{ method = "PUT"; path = "/api/operations/saved-views"; route_family = "saved_views"; planned_status = "required"; implemented_status = "implemented"; source_token = "put_operations_saved_view" },
    @{ method = "DELETE"; path = "/api/operations/saved-views/:view_id"; route_family = "saved_views"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/saved-views/:view_id"' },
    @{ method = "GET"; path = "/api/operations/sla-rules"; route_family = "sla_rules"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_sla_rules" },
    @{ method = "POST"; path = "/api/operations/sla-rules"; route_family = "sla_rules"; planned_status = "required"; implemented_status = "implemented"; source_token = "post_operations_sla_rule" },
    @{ method = "GET"; path = "/api/operations/reason-codes"; route_family = "reason_codes"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_reason_codes" },
    @{ method = "POST"; path = "/api/operations/reason-codes"; route_family = "reason_codes"; planned_status = "required"; implemented_status = "implemented"; source_token = "post_operations_reason_code" },
    @{ method = "GET"; path = "/api/operations/handoffs"; route_family = "handoffs"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_handoffs" },
    @{ method = "POST"; path = "/api/operations/handoffs"; route_family = "handoffs"; planned_status = "required"; implemented_status = "implemented"; source_token = "post_operations_handoff" },
    @{ method = "GET"; path = "/api/operations/supervisor-reviews"; route_family = "supervisor_reviews"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_supervisor_reviews" },
    @{ method = "POST"; path = "/api/operations/supervisor-reviews"; route_family = "supervisor_reviews"; planned_status = "required"; implemented_status = "implemented"; source_token = "post_operations_supervisor_review" },
    @{ method = "POST"; path = "/api/operations/supervisor-reviews/:review_id/decision"; route_family = "supervisor_reviews"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/supervisor-reviews/:review_id/decision"' },
    @{ method = "GET"; path = "/api/operations/data-quality"; route_family = "data_quality"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_data_quality" },
    @{ method = "POST"; path = "/api/operations/data-quality/:issue_id/correction"; route_family = "data_quality"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/data-quality/:issue_id/correction"' },
    @{ method = "POST"; path = "/api/operations/exports"; route_family = "exports"; planned_status = "required"; implemented_status = "implemented"; source_token = "post_operations_export" },
    @{ method = "GET"; path = "/api/operations/exports/:export_id/download"; route_family = "exports"; planned_status = "required"; implemented_status = "implemented"; source_token = '"/exports/:export_id/download"' },
    @{ method = "GET"; path = "/api/operations/retention-policy"; route_family = "retention_policy"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_retention_policy" },
    @{ method = "POST"; path = "/api/operations/legal-holds"; route_family = "legal_holds"; planned_status = "required"; implemented_status = "implemented"; source_token = "post_operations_legal_hold" },
    @{ method = "GET"; path = "/api/operations/activity"; route_family = "activity"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_activity" },
    @{ method = "GET"; path = "/api/operations/visibility-contract"; route_family = "visibility_contract"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_visibility_contract" },
    @{ method = "GET"; path = "/api/operations/observability"; route_family = "observability"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_observability" },
    @{ method = "POST"; path = "/api/operations/bulk-review"; route_family = "bulk_review"; planned_status = "required"; implemented_status = "implemented"; source_token = "post_operations_bulk_review" },
    @{ method = "GET"; path = "/api/operations/audit"; route_family = "audit"; planned_status = "required"; implemented_status = "implemented"; source_token = "get_operations_audit" }
)

function Get-RouteKey($route) {
    return "$($route.method) $($route.path)"
}

function Test-RouteDocContains($method, $path) {
    $escapedPath = [regex]::Escape($path)
    $pattern = "(?m)\b$method\s+$escapedPath(\b|[``,.;)\s?])"
    return [regex]::IsMatch($routeDocs, $pattern)
}

$failures = New-Object System.Collections.Generic.List[string]
$implementedByKey = @{}

foreach ($route in $implementedRoutes) {
    $key = Get-RouteKey $route
    $implementedByKey[$key] = $route

    if (-not $backendSource.Contains($route.source_token)) {
        $failures.Add("implemented route source token missing: method=$($route.method); path=$($route.path); route_family=$($route.route_family); planned_status=$($route.planned_status); implemented_status=$($route.implemented_status)")
    }

    if (-not (Test-RouteDocContains $route.method $route.path)) {
        $failures.Add("implemented route missing from apiroutes.md: method=$($route.method); path=$($route.path); route_family=$($route.route_family); planned_status=$($route.planned_status); implemented_status=$($route.implemented_status)")
    }
}

$documentedMatches = [regex]::Matches($routeDocs, '\b(GET|POST|PUT|PATCH|DELETE)\s+/api/operations/[^\s`,.;)]*')
foreach ($match in $documentedMatches) {
    $raw = ($match.Value -replace '\s+', ' ').Trim()
    $parts = $raw.Split(' ', 2)
    if ($parts.Count -ne 2) {
        continue
    }

    $method = $parts[0]
    $path = $parts[1].Split('?')[0]
    $key = "$method $path"

    if (-not $implementedByKey.ContainsKey($key)) {
        $failures.Add("documented Operations route is not in implemented inventory: method=$method; path=$path; route_family=unknown; planned_status=documented; implemented_status=missing")
    }
}

if ($failures.Count -gt 0) {
    foreach ($failure in $failures) {
        Write-Error $failure
    }
    exit 1
}

Write-Output "Operations route documentation drift check passed."
