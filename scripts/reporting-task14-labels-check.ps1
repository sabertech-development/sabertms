$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'Run Details',
    'Run state',
    'Rows returned',
    'Access level',
    'Data source',
    'Completed at',
    'Failure reason',
    'reporting_report_title',
    'Support diagnostics',
    'Report key',
    'Run route'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 14 label marker missing: $marker"
    }
}

foreach ($forbidden in @(
    '("Run ID".to_string(), run.run_id.clone())',
    '("Generated from".to_string()',
    '("Error".to_string()',
    'Run Metadata',
    'format!("{} - {}", preset.report_key'
)) {
    if ($source -match [regex]::Escape($forbidden)) {
        throw "Reporting Task 14 normal technical label still present: $forbidden"
    }
}

foreach ($marker in @(
    'reporting_task_14_operator_labels',
    'Browser route `/reporting`',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 14 marker: $marker"
    }
}

if ($tracker -match '### Task 14 - Rename Technical Labels For Operators') {
    throw "Reporting Task 14 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 14 operator labels check passed."
