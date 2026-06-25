$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-date-field',
    'reporting-required-label',
    '"Required"',
    'aria-describedby="reporting-date-from-error"',
    'aria-describedby="reporting-date-to-error"',
    'aria-invalid=move || reporting_date_from_error',
    'aria-invalid=move || reporting_date_to_error',
    'reporting-date-validation',
    'Date from is required',
    'Date to is required',
    'Date to must be on or after date from'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 7 date validation marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting-date-shortcuts',
    'Today',
    'This Week',
    'This Month',
    'Last 30 Days',
    'Quarter',
    'Year To Date',
    'reporting_apply_date_shortcut',
    'reporting_date_range_for_shortcut'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 7 date shortcut marker missing: $marker"
    }
}

foreach ($marker in @(
    '.reporting-date-field',
    '.reporting-required-label',
    '.reporting-date-validation',
    '.reporting-date-shortcuts'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 7 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_7_date_filter_ux',
    'Browser route `/reporting`',
    'POST /api/finance/reports/:report_key/run',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 7 marker: $marker"
    }
}

if ($tracker -match '### Task 7 - Improve Required Date Filter UX') {
    throw "Reporting Task 7 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 7 date UX check passed."
