$ErrorActionPreference = "Stop"

function Assert-Contains {
    param([string]$Path, [string]$Pattern, [string]$Label)
    $content = Get-Content -Raw -Path $Path
    if ($content -notmatch [regex]::Escape($Pattern)) {
        throw "Missing ${Label} in ${Path}: ${Pattern}"
    }
}

function Assert-NotContains {
    param([string]$Path, [string]$Pattern, [string]$Label)
    $content = Get-Content -Raw -Path $Path
    if ($content -match [regex]::Escape($Pattern)) {
        throw "Unexpected ${Label} in ${Path}: ${Pattern}"
    }
}

$backend = "backend/src/api/finance_reports.rs"
$domain = "backend/src/domain/reporting.rs"
$smoke = "backend/src/api/mod.rs"
$frontend = "frontend/src/pages/reporting.rs"
$styles = "frontend/styles.css"
$doc = "docs/reporting-reconciliation-trust-indicators.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    '/reconciliation',
    'get_finance_report_reconciliation',
    'report_reconciliation_json',
    'report_run_trust_json',
    '"trust": report_run_trust_json',
    'last_reconciled_at',
    'source_freshness',
    'variance_warnings',
    'source_cutoff',
    'confidence_state',
    'finance_report_reconciliation_read'
)) {
    Assert-Contains $backend $marker "backend reconciliation marker"
}

foreach ($marker in @(
    'GET /api/finance/reports/reconciliation',
    'finance_report_reconciliation_read'
)) {
    Assert-Contains $domain $marker "domain reconciliation contract"
}

Assert-Contains $smoke '/api/finance/reports/reconciliation' "route smoke reconciliation"

foreach ($marker in @(
    'ReportingReconciliationResponse',
    'reconciliation',
    'reporting_reconciliation_route',
    'reporting-trust-panel',
    'Reconciliation and trust indicators',
    'reporting_reconciliation_text',
    'reporting_reconciliation_warnings',
    'trust: Value'
)) {
    Assert-Contains $frontend $marker "frontend reconciliation marker"
}

Assert-Contains $styles '.reporting-trust-panel' "trust panel style"

foreach ($marker in @(
    'GET /api/finance/reports/reconciliation',
    'GET /api/finance/reports/runs/:run_id',
    'last reconciled timestamp',
    'source freshness',
    'variance warnings',
    'confidence state',
    'does not expose raw SQL'
)) {
    Assert-Contains $doc $marker "reconciliation evidence"
}

foreach ($marker in @(
    'reporting_task_28_reconciliation_trust',
    'GET /api/finance/reports/reconciliation',
    'GET /api/finance/reports/runs/:run_id',
    'finance_report_reconciliation_read',
    'docs/reporting-reconciliation-trust-indicators.md'
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-NotContains $tracker "### Task 28 - Add Reconciliation And Trust Indicators" "completed tracker task"

Write-Host "Reporting Task 28 reconciliation trust contract passed."
