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

$frontend = "frontend/src/pages/reporting.rs"
$styles = "frontend/styles.css"
$doc = "docs/reporting-row-drilldown.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    'reporting-drilldown-panel',
    'Report row drilldown links',
    'Related records',
    'reporting_drilldown_links',
    '/loads',
    '/customers',
    '/carriers',
    '/documents',
    '/accounting',
    '/audit',
    'financial_restricted',
    'can_view_restricted'
)) {
    Assert-Contains $frontend $marker "frontend row drilldown marker"
}

Assert-Contains $styles '.reporting-drilldown-panel' "drilldown panel style"
Assert-Contains $styles '.reporting-drilldown-links' "drilldown links style"

foreach ($marker in @(
    '/loads',
    '/customers',
    '/carriers',
    '/documents',
    '/accounting',
    '/audit',
    'GET /api/finance/reports/runs/:run_id',
    'does not add a new backend route'
)) {
    Assert-Contains $doc $marker "drilldown evidence"
}

foreach ($marker in @(
    'reporting_task_29_row_drilldown',
    'GET /api/finance/reports/runs/:run_id',
    '/loads',
    '/customers',
    '/carriers',
    '/documents',
    'docs/reporting-row-drilldown.md'
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-NotContains $tracker "### Task 29 - Add Drilldown From Report Rows" "completed tracker task"

Write-Host "Reporting Task 29 row drilldown contract passed."
