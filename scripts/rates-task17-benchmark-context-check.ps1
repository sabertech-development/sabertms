$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/benchmarks", get(list_finance_rate_benchmarks))',
    'route("/:rate_id/benchmarks", get(get_finance_rate_benchmarks))',
    'async fn list_finance_rate_benchmarks',
    'async fn get_finance_rate_benchmarks',
    'finance_rate_benchmark_context',
    'source_timestamp',
    'confidence_score',
    'permission_policy',
    'provider_payload_redacted',
    'support_safe_degraded_state',
    'benchmark_provider_unavailable',
    'informational_only',
    'approval_driving',
    'cannot_bypass_approval',
    'excluded_from_authoritative_rating',
    'no_guessed_benchmark_values',
    'finance_rate_exists'
)

$frontendMarkers = @(
    'Benchmark and market comparison',
    'Reference only',
    'Permission gated benchmark',
    'Provider degradation hides values',
    'No guessed benchmark values'
)

$routeMarkers = @(
    'Rates Task 17 benchmark and market rate context route impact',
    'GET /api/finance/rates/benchmarks',
    'GET /api/finance/rates/:rate_id/benchmarks',
    'benchmark_provider_unavailable',
    'provider_payload_redacted=true',
    'approval_driving=false',
    'cannot_bypass_approval=true'
)

foreach ($marker in $backendMarkers) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend marker: $marker"
    }
}

foreach ($marker in $frontendMarkers) {
    if ($frontend -notlike "*$marker*") {
        throw "Missing frontend marker: $marker"
    }
}

foreach ($marker in $routeMarkers) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 17 - Implement Benchmark And Market Rate Context*") {
    throw "Task 17 still present in rates.md"
}

Write-Host "Rates Task 17 benchmark context check passed."
