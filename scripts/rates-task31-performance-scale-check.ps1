$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$markers = @(
    'finance_rate_performance_scale_context',
    'pagination_cursor_behavior',
    'row_caps',
    'import_size_limits',
    'export_limits',
    'lookup_latency_budget_ms',
    'matching_latency_budget_ms',
    'explain_latency_budget_ms',
    'formula_latency_budget_ms',
    'slow_query_protection',
    'empty_export_behavior',
    'timeout_behavior',
    'provider_unavailable_behavior',
    'too_large',
    'timeout',
    'provider_unavailable',
    'degraded',
    'large_rate_books_usable_without_page_wide_scroll',
    'layout_collapse_prevented',
    'operator_safe_degraded_states'
)

foreach ($marker in $markers) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend marker: $marker"
    }
}

foreach ($marker in @(
    'Rates Task 31 performance scale and degraded states route impact',
    'list, lookup, explain, import, export, rate book, event, and support routes',
    'Too-large, timeout, provider unavailable, and degraded states are operator-safe',
    'no browser route, API route'
)) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 31 - Implement Performance, Scale, And Degraded States*") {
    throw "Task 31 still present in rates.md"
}

Write-Host "Rates Task 31 performance scale check passed."
