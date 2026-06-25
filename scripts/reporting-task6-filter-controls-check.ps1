$ErrorActionPreference = "Stop"

$source = Get-Content -Raw "frontend/src/pages/reporting.rs"
$styles = Get-Content -Raw "frontend/styles.css"
$routes = Get-Content -Raw "apiroutes.md"
$tracker = Get-Content -Raw "reporting.md"

foreach ($marker in @(
    'reporting-filter-controls',
    'Customer filter',
    'Carrier filter',
    'Load status filter',
    'Mode filter',
    'Office or team filter',
    'Include archived loads',
    'reporting-filter-validation',
    'Optional filters are ready',
    'reporting_filter_control_error',
    'reporting_insert_filter'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 6 explicit filter marker missing: $marker"
    }
}

foreach ($marker in @(
    'Advanced JSON filters',
    'reporting-advanced-filter-json',
    'permissions.get().can_view_restricted',
    'allow_advanced_filters'
)) {
    if ($source -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 6 support/admin advanced filter marker missing: $marker"
    }
}

foreach ($forbidden in @(
    'aria-label="Optional JSON filters"',
    'placeholder=r#"{"customer":"Acme"}"#`r`n                                prop:value=move || filters_json.get()',
    'let filters_json = create_rw_signal'
)) {
    if ($source -match [regex]::Escape($forbidden)) {
        throw "Reporting Task 6 normal-user raw JSON filter marker still present: $forbidden"
    }
}

foreach ($marker in @(
    '.reporting-filter-controls',
    '.reporting-filter-validation',
    '.reporting-advanced-filter-json'
)) {
    if ($styles -notmatch [regex]::Escape($marker)) {
        throw "Reporting Task 6 style marker missing: $marker"
    }
}

foreach ($marker in @(
    'reporting_task_6_filter_controls',
    'Browser route `/reporting`',
    'POST /api/finance/reports/:report_key/run',
    'adds no backend route'
)) {
    if ($routes -notmatch [regex]::Escape($marker)) {
        throw "apiroutes.md missing Reporting Task 6 marker: $marker"
    }
}

if ($tracker -match '### Task 6 - Replace Optional Filter JSON With Real Controls') {
    throw "Reporting Task 6 is still present in reporting.md after completion."
}

Write-Host "Reporting Task 6 filter controls check passed."
