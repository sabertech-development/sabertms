$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'selected_export_columns',
    'reporting-column-selector',
    'Export column selection',
    'reporting_available_columns',
    'reporting_toggle_column',
    'reporting_merge_selected_columns',
    'reporting_filter_columns',
    'selected_columns',
    'redaction_state'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 20 column source marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-column-selector',
    '.reporting-column-selector button.active'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 20 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_20_column_selection',
    'GET /api/finance/reports/presets',
    'POST /api/finance/reports/presets',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 20 marker: $marker"
    }
}

if ($tracker -match '### Task 20 - Add Column Selection Per Report') {
    throw "Reporting Task 20 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 20 column selection check passed."
