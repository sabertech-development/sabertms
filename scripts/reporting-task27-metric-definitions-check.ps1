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

$backend = "backend/src/api/finance_reports.rs"
$domain = "backend/src/domain/reporting.rs"
$smoke = "backend/src/api/mod.rs"
$frontend = "frontend/src/pages/reporting.rs"
$styles = "frontend/styles.css"
$doc = "docs/reporting-metric-definitions-ui.md"
$routeDoc = "apiroutes.md"
$tracker = "reporting.md"

foreach ($marker in @(
    '/:report_key/metrics',
    'get_finance_report_metrics',
    'report_metric_definitions',
    'metric_definition_json',
    'business_definition',
    'calculation_rule',
    'source_tables',
    'raw_sql_exposed',
    'finance_report_metrics_read'
)) {
    Assert-Contains $backend $marker "backend metric definition marker"
}

foreach ($marker in @(
    'GET /api/finance/reports/:report_key/metrics',
    'finance_report_metrics_read'
)) {
    Assert-Contains $domain $marker "domain metric definition contract"
}

Assert-Contains $smoke '/api/finance/reports/margin_summary/metrics' "route smoke metrics"

foreach ($marker in @(
    'ReportingMetricDefinition',
    'ReportingMetricsResponse',
    'selected_metrics',
    'reporting_metrics_route',
    'Metric glossary',
    'Calculation',
    'Sources',
    'Freshness',
    'Owner',
    'Caveats',
    'reporting-metric-glossary'
)) {
    Assert-Contains $frontend $marker "frontend metric glossary marker"
}

Assert-Contains $styles '.reporting-metric-glossary-list' "metric glossary style"
Assert-Contains $styles '.reporting-metric-glossary-row' "metric row style"

foreach ($marker in @(
    'GET /api/finance/reports/:report_key/metrics',
    'business definition',
    'calculation rule',
    'source tables',
    'freshness',
    'owner',
    'caveats',
    'does not expose raw SQL'
)) {
    Assert-Contains $doc $marker "metric definition evidence"
}

foreach ($marker in @(
    'reporting_task_27_metric_definitions_ui',
    'GET /api/finance/reports/:report_key/metrics',
    'finance_report_metrics_read',
    'docs/reporting-metric-definitions-ui.md'
)) {
    Assert-Contains $routeDoc $marker "route documentation"
}

Assert-NotContains $tracker "### Task 27 - Surface Metric Definitions In The UI" "completed tracker task"

Write-Host "Reporting Task 27 metric definitions contract passed."
