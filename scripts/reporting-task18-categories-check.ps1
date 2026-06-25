$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-category-nav',
    'reporting-recent-report-nav',
    'Report categories',
    'Recently used reports',
    'Finance',
    'Operations',
    'Customers',
    'Carriers',
    'Loads',
    'Compliance',
    'Exceptions',
    'Executive',
    'reporting_recent_report_keys'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 18 category marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-category-nav',
    '.reporting-recent-report-nav',
    '.reporting-category-nav button.active'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 18 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_18_categories_navigation',
    'GET /api/finance/reports?include_runs=true',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 18 marker: $marker"
    }
}

if ($tracker -match '### Task 18 - Add Report Categories And Navigation') {
    throw "Reporting Task 18 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 18 categories check passed."
