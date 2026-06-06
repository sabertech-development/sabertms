param()

$ErrorActionPreference = "Stop"

$backendPath = "backend/src/api/operations.rs"
$frontendPath = "frontend/src/pages/operations.rs"
$routeDocsPath = "apiroutes.md"

foreach ($file in @($backendPath, $frontendPath, $routeDocsPath)) {
    if (-not (Test-Path -LiteralPath $file)) {
        throw "Operations error-copy check failed. Missing required file: $file"
    }
}

$backend = Get-Content -LiteralPath $backendPath -Raw
$frontend = Get-Content -LiteralPath $frontendPath -Raw
$routeDocs = Get-Content -LiteralPath $routeDocsPath -Raw

$requiredBackendTerms = @(
    "OperationsErrorBody",
    "OperationsErrorCopyContract",
    "operations_error_copy_contract",
    "operations_error_message",
    "operations_error_next_action",
    "authentication_required",
    "forbidden",
    "database_unconfigured",
    "operations_export_failed",
    "operations_export_rate_limited",
    "operations_sla_rule_module_required",
    "provider_degraded",
    "operations_error_copy_contract_covers_required_failure_classes"
)

foreach ($term in $requiredBackendTerms) {
    if (-not $backend.Contains($term)) {
        throw "Operations error-copy check failed. Missing backend contract term: $term"
    }
}

$requiredFrontendTerms = @(
    "operations_standard_state",
    "Permission denied",
    "Request failed",
    "Some data is partially available.",
    "Ask an administrator to review access.",
    "Retry when the service is available.",
    "Use current rows and retry paused actions later."
)

foreach ($term in $requiredFrontendTerms) {
    if (-not $frontend.Contains($term)) {
        throw "Operations error-copy check failed. Missing frontend operator-copy term: $term"
    }
}

$requiredRouteDocs = @(
    "Operations error-copy contract",
    "auth failure",
    "permission denial",
    "database unavailable",
    "export failure",
    "rate limit",
    "validation failure",
    "provider degraded",
    "raw SQL",
    "stack traces",
    "credentials",
    "tokens",
    "database URLs",
    "provider payloads",
    "private notes",
    "precise coordinates",
    "Admin audit views may retain sanitized technical evidence",
    "scripts/operations-error-copy-check.ps1"
)

foreach ($term in $requiredRouteDocs) {
    if (-not $routeDocs.Contains($term)) {
        throw "Operations error-copy check failed. Missing route documentation term: $term"
    }
}

$operatorCopyPatterns = @(
    '=>\s*"[^"]+"',
    'label:\s*"[^"]+"',
    'detail:\s*"[^"]+"',
    'next_step:\s*"[^"]+"'
)

$operatorCopy = @()
foreach ($pattern in $operatorCopyPatterns) {
    $operatorCopy += [regex]::Matches($backend, $pattern) | ForEach-Object { $_.Value }
    $operatorCopy += [regex]::Matches($frontend, $pattern) | ForEach-Object { $_.Value }
}

$forbiddenOperatorTerms = @(
    "postgres://",
    "database url",
    "authorization header",
    "bearer token",
    "session cookie",
    "password",
    "secret",
    "raw provider payload",
    "provider payload",
    "private note",
    "precise coordinate",
    "latitude",
    "longitude",
    "stack trace",
    "sql error"
)

$operatorCopyJoined = ($operatorCopy -join "`n").ToLowerInvariant()
foreach ($term in $forbiddenOperatorTerms) {
    if ($operatorCopyJoined.Contains($term)) {
        throw "Operations error-copy check failed. Operator copy leaked forbidden term: $term"
    }
}

Write-Output "Operations error-copy check passed."
