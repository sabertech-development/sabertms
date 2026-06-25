$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-metadata-summary',
    'Report metadata summary',
    'reporting-metadata-grid',
    'Data source',
    'Required dates',
    'Available exports',
    'Access',
    'Restrictions',
    'reporting_report_summary'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 5 metadata marker missing: $marker"
    }
}

foreach ($forbidden in @(
    '("Key".to_string(), report.report_key.clone())',
    '("Sources".to_string(), report.source_summary.clone())',
    '("Formats".to_string(), joined_or_dash(&report.supported_formats))',
    'reporting_report_rows'
)) {
    if ($source -match [regex]::Escape($forbidden)) {
        throw "Reporting Task 5 normal metadata still exposes technical/table marker: $forbidden"
    }
}

foreach ($marker in @(
    'Support diagnostics',
    'Report key',
    'technical_key',
    'Run route',
    'technical_run_route'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 5 support diagnostic marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-metadata-summary',
    '.reporting-metadata-grid',
    '.reporting-metadata-grid dt',
    '.reporting-metadata-grid dd'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 5 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_5_metadata_panel',
    'Browser route `/reporting`',
    'GET /api/finance/reports/catalog',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 5 marker: $marker"
    }
}

if ($tracker -match '### Task 5 - Simplify Report Metadata Panel') {
    throw "Reporting Task 5 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 5 metadata panel check passed."
