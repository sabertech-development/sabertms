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
$doc = "docs/reporting-run-audit-timeline.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    '/runs/:run_id/audit',
    'get_finance_report_run_audit',
    'report_run_audit_timeline_json',
    'report_audit_event_json',
    'finance_report_run_audit_read',
    'run_created',
    'report_executed',
    'export_generated',
    'canceled',
    'failed',
    'retained',
    'expired'
)) {
    Assert-Contains $backend $marker "backend audit timeline marker"
}

foreach ($marker in @(
    'GET /api/finance/reports/runs/:run_id/audit',
    'finance_report_run_audit_read'
)) {
    Assert-Contains $domain $marker "domain audit timeline contract"
}

Assert-Contains $smoke '/api/finance/reports/runs/{id}/audit' "route smoke audit timeline"

foreach ($marker in @(
    'ReportingAuditTimelineResponse',
    'audit_events',
    'reporting_run_audit_route',
    'Audit timeline',
    'reporting-audit-timeline',
    'reporting_value_text'
)) {
    Assert-Contains $frontend $marker "frontend audit timeline marker"
}

Assert-Contains $styles '.reporting-audit-timeline' "audit timeline style"
Assert-Contains $styles '.reporting-audit-timeline-row' "audit timeline row style"

foreach ($marker in @(
    'GET /api/finance/reports/runs/:run_id/audit',
    'event key',
    'timestamp',
    'actor user id',
    'correlation id',
    'safe reason',
    'does not expose credentials'
)) {
    Assert-Contains $doc $marker "audit timeline evidence"
}

foreach ($marker in @(
    'reporting_task_30_run_audit_timeline',
    'GET /api/finance/reports/runs/:run_id/audit',
    'finance_report_run_audit_read',
    'docs/reporting-run-audit-timeline.md'
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-NotContains $tracker "### Task 30 - Add Audit Timeline Per Report Run" "completed tracker task"

Write-Host "Reporting Task 30 run audit timeline contract passed."
