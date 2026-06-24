$ErrorActionPreference = "Stop"

$backend = Get-Content "backend/src/api/finance_rates.rs" -Raw
$frontend = Get-Content "frontend/src/page_frame.rs" -Raw
$routes = Get-Content "apiroutes.md" -Raw
$tasks = Get-Content "rates.md" -Raw

$backendMarkers = @(
    'route("/audit/export", get(export_finance_rate_audit))',
    'route("/:rate_id/legal-hold", post(place_finance_rate_legal_hold))',
    'route("/:rate_id/release-hold", post(release_finance_rate_legal_hold))',
    'route("/:rate_id/audit", get(get_finance_rate_audit))',
    'FinanceRateGovernanceMutation',
    'finance_rate_governance_mutation',
    'finance_rate_retention_legal_hold_context',
    'governed_records_cannot_be_hard_deleted',
    'hard_delete_allowed',
    'hard_delete_blocked',
    'audit_output_permissioned',
    'audit_output_redacted',
    'Rate record retention',
    'Rate version retention',
    'Import retention',
    'Export retention',
    'Audit event retention'
)

$frontendMarkers = @(
    'Recovery, retention, governance, and observability',
    'Rate record retention',
    'Rate version retention',
    'Audit event retention',
    'Legal hold or retention question'
)

$routeMarkers = @(
    'Rates Task 25 governance retention legal hold and audit route impact',
    'POST /api/finance/rates/:rate_id/legal-hold',
    'POST /api/finance/rates/:rate_id/release-hold',
    'GET /api/finance/rates/:rate_id/audit',
    'GET /api/finance/rates/audit/export',
    'hard_delete_allowed=false',
    'hard_delete_blocked=true',
    'permissioned redacted output'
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

if ($tasks -like "*Task 25 - Implement Governance, Retention, Legal Hold, And Audit*") {
    throw "Task 25 still present in rates.md"
}

Write-Host "Rates Task 25 governance and audit check passed."
