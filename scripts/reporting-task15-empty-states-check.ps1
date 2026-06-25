$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting_incomplete_state',
    'reporting-incomplete-state',
    'Select a report',
    'Required dates incomplete',
    'Reporting access needed',
    'Export not ready',
    'No reports match',
    'No saved presets',
    'No report runs yet',
    'No exports available',
    'reporting-export-empty'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 15 empty-state marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-incomplete-state',
    '.reporting-export-empty'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 15 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_15_empty_states',
    'Browser route `/reporting`',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 15 marker: $marker"
    }
}

if ($tracker -match '### Task 15 - Add Useful Empty And Incomplete States') {
    throw "Reporting Task 15 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 15 empty states check passed."
