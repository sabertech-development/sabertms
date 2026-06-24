$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/readiness", get(get_finance_rate_readiness))',
    'route("/rebuild-conflicts", post(rebuild_finance_rate_conflicts))',
    'route("/rebuild-lookup-index", post(rebuild_finance_rate_lookup_index))',
    'route("/backfill-snapshots", post(backfill_finance_rate_snapshots))',
    'FinanceRateRecoveryRequest',
    'finance_rate_recovery_mutation',
    'finance_rate_recovery_backfill_context',
    'bad_imports',
    'missing_versions',
    'missing_audit_rows',
    'bad_formula_output',
    'missing_selected_rate_snapshots',
    'conflict_index_drift',
    'lookup_index_drift',
    'broken_rate_book_links',
    'incorrect_approvals',
    'incorrect_manual_edits',
    'select_only_readiness_required',
    'readiness_script_is_select_only',
    'support_admin_permission_required',
    'finance_rate_recovery_owner_approval_required'
)

$frontendMarkers = @(
    'Migration and backfill readiness',
    'Bad-import disaster recovery',
    'Stale edit recovery paths'
)

$routeMarkers = @(
    'Rates Task 26 disaster recovery backfill and replay route impact',
    'GET /api/finance/rates/readiness',
    'POST /api/finance/rates/rebuild-conflicts',
    'POST /api/finance/rates/rebuild-lookup-index',
    'POST /api/finance/rates/backfill-snapshots',
    'readiness_script_is_select_only=true',
    'finance_rate_recovery_owner_approval_required',
    'support/admin permission',
    'owner approval'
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

if ($tasks -like "*Task 26 - Implement Disaster Recovery, Backfill, And Replay*") {
    throw "Task 26 still present in rates.md"
}

Write-Host "Rates Task 26 recovery and backfill check passed."
