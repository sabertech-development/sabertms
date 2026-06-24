$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/observability", get(get_finance_rate_observability))',
    'route("/:rate_id/diagnostics", get(get_finance_rate_diagnostics))',
    'async fn get_finance_rate_observability',
    'async fn get_finance_rate_diagnostics',
    'finance_rate_observability_context',
    'route_health',
    'import_failures',
    'approval_bottlenecks',
    'export_failures',
    'slow_queries',
    'permission_denials',
    'conflict_counts',
    'rating_no_match_events',
    'stale_edit_conflicts',
    'rollback_events',
    'event_outbox_failures',
    'redaction_decisions',
    'support_safe_summaries',
    'collapsed_by_default',
    'permission_gated',
    'raw_sql_exposed',
    'stack_traces_exposed',
    'provider_payloads_exposed',
    'credentials_exposed',
    'tokens_exposed',
    'database_urls_exposed',
    'private_notes_exposed',
    'unrestricted_restricted_values_exposed'
)

$routeMarkers = @(
    'Rates Task 27 observability and support diagnostics route impact',
    'GET /api/finance/rates/observability',
    'GET /api/finance/rates/:rate_id/diagnostics',
    'finance.rates.support',
    'collapsed-by-default',
    'never expose raw SQL, stack traces, provider payloads, credentials, tokens, database URLs, private notes, or unrestricted restricted values'
)

foreach ($marker in $backendMarkers) {
    if ($backend -notlike "*$marker*") {
        throw "Missing backend marker: $marker"
    }
}

foreach ($marker in $routeMarkers) {
    if ($routes -notlike "*$marker*") {
        throw "Missing apiroutes marker: $marker"
    }
}

if ($tasks -like "*Task 27 - Implement Observability And Support Diagnostics*") {
    throw "Task 27 still present in rates.md"
}

Write-Host "Rates Task 27 observability diagnostics check passed."
