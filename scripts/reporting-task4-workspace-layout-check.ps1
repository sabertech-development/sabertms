$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($forbidden in @(
    'queue-tabs enterprise-saved-view-tabs',
    'active_tab',
    'active_tab == "Run History"',
    'active_tab != "Export Ready"',
    'active_tab != "Restricted"'
)) {
    if ($source -match [regex]::Escape($forbidden)) {
        throw "Reporting Task 4 internal-state tab marker still present: $forbidden"
    }
}

foreach ($marker in @(
    'reporting-report-picker-area',
    'Reporting catalog',
    'reporting-run-history-section',
    'Report run and export history',
    'reporting-run-history-list',
    'reporting-run-history-row',
    'Review',
    'Export',
    'fetch_reporting_run'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 4 workspace marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-report-picker-area',
    '.reporting-run-history-section',
    '.reporting-run-history-row'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 4 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_4_workspace_layout',
    'GET /api/finance/reports?include_runs=true',
    'GET /api/finance/reports/runs/:run_id',
    'GET /api/finance/reports/runs/:run_id/export?format=csv',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 4 marker: $marker"
    }
}

if ($tracker -match '### Task 4 - Replace Internal-State Tabs With Report Workspace Layout') {
    throw "Reporting Task 4 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 4 workspace layout check passed."
