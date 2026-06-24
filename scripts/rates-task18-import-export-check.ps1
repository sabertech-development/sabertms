$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/import/validate", post(validate_finance_rate_import))',
    'route("/import", post(import_finance_rates))',
    'route("/imports/:import_id", get(get_finance_rate_import))',
    '"/imports/:import_id/rejected-rows"',
    'async fn get_finance_rate_import',
    'async fn get_finance_rate_import_rejected_rows',
    'accepted_count',
    'rejected_count',
    'warning_count',
    'duplicate_rows',
    'overlap_conflicts',
    'missing_required_fields',
    'permission_restricted_values',
    'skipped_rows',
    'formula_errors',
    'currency_errors',
    'approval_required_rows',
    'bad_rows_never_apply_silently',
    'dry_run_supported',
    'partial_success_supported',
    'stable_failure_output',
    'filter_summary',
    'generated_timestamp',
    'export_actor',
    'visible_columns',
    'header_only_export',
    'audit_reference',
    'restricted_financial_fields_hidden'
)

$frontendMarkers = @(
    'accepted rows:',
    'rejected rows',
    'validation token',
    'Rejected rows download',
    'Import Review'
)

$routeMarkers = @(
    'Rates Task 18 import review and export controls route impact',
    'POST /api/finance/rates/import/validate',
    'POST /api/finance/rates/import',
    'GET /api/finance/rates/imports/:import_id',
    'GET /api/finance/rates/imports/:import_id/rejected-rows',
    'GET /api/finance/rates/export',
    'bad rows never apply silently',
    'apply_token_state=not_available',
    'redacts cost, buy-rate, margin, carrier-pay'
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

if ($tasks -like "*Task 18 - Implement Import Review And Export Controls*") {
    throw "Task 18 still present in rates.md"
}

Write-Host "Rates Task 18 import review and export controls check passed."
