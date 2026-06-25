$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-catalog-section',
    'reporting-catalog-toolbar',
    'Search report catalog',
    'Filter report catalog by category',
    'reporting-catalog-list',
    'reporting-catalog-card',
    'reporting-catalog-facts',
    'reporting-favorite-button',
    'reporting_catalog_cards',
    'reporting_catalog_categories',
    'reporting_report_category',
    'reporting_toggle_favorite',
    'No reports match',
    'Select to run'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 8 catalog marker missing: $marker"
    }
}

foreach ($forbidden in @(
    'enterprise-work-table',
    '<th>"Sources"</th>',
    'reporting_catalog_rows',
    'ReportingTableRow'
)) {
    if ($source -match [regex]::Escape($forbidden)) {
        throw "Reporting Task 8 old catalog table marker still present: $forbidden"
    }
}

foreach ($marker in @(
    '.reporting-catalog-section',
    '.reporting-catalog-toolbar',
    '.reporting-catalog-list',
    '.reporting-catalog-card',
    '.reporting-catalog-facts',
    '.reporting-catalog-actions'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 8 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_8_catalog_surface',
    'Browser route `/reporting`',
    'GET /api/finance/reports/catalog',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 8 marker: $marker"
    }
}

if ($tracker -match '### Task 8 - Make The Report Catalog Useful') {
    throw "Reporting Task 8 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 8 catalog check passed."
