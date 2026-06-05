$ErrorActionPreference = 'Stop'

# Contract evidence paths: frontend/src/pages/customers.rs, docs/customers-performance-dashboard.md.

$Root = Split-Path -Parent $PSScriptRoot
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0184_customer_scorecard_revenue.sql'
$DocsPath = Join-Path $Root 'docs/customers-performance-dashboard.md'
$ScorecardDocsPath = Join-Path $Root 'docs/customers-scorecards.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$CustomersTasksPath = Join-Path $Root 'customers.md'
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$ScorecardDocs = Get-Content -Raw -LiteralPath $ScorecardDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$CustomersTasks = Get-Content -Raw -LiteralPath $CustomersTasksPath

$Missing = @()

foreach ($Fragment in @(
    '("performance-dashboard", "Performance Dashboard")',
    'CustomerPerformanceDashboardMetric',
    'customer_performance_dashboard_view',
    'customer_performance_dashboard_metrics',
    'performance-dashboard compact-dashboard',
    'metric-card',
    'customer_scorecard_revenue_value',
    'customer_scorecard_margin_value',
    'financial_restricted',
    'source_href: "#scorecard"',
    'source_href: "#service-failures"',
    'source_href: "#risk"',
    'source_href: "#tasks"',
    'source_href: "#invoice-disputes"',
    'source_href: "#claims"',
    'source_href: "#tenders"',
    'source_href: "#documents"',
    'customer_performance_open_issues',
    'customer_document_compliance_value',
    'customer_inspector_tabs_contract_covers_required_sections_dense_rendering_and_anchor_scroll'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer performance dashboard frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'revenue_amount',
    'redact_customer_scorecard_financial_fields',
    'customer_can_view_rate_fields',
    'financial_restricted = true',
    'customer_scorecard_financial_forbidden',
    'customer_scorecard_audit_snapshot'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer performance dashboard backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'alter table customer_scorecards',
    'add column if not exists revenue_amount numeric',
    'customer_scorecards_revenue_amount_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer performance dashboard migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Performance Dashboard',
    'volume',
    'revenue',
    'margin',
    'service level',
    'open issues',
    'open tasks',
    'disputes',
    'claims',
    'tender performance',
    'document compliance',
    'source records',
    'financial_restricted',
    'Restricted',
    'scripts/customers-performance-dashboard-check.ps1',
    'adds no backend route'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer performance dashboard docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0184_customer_scorecard_revenue.sql',
    'revenue visibility',
    'revenue_amount: null',
    'financial_restricted: true'
)) {
    if ($ScorecardDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer performance dashboard scorecard docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer performance dashboard',
    'docs/customers-performance-dashboard.md',
    'scripts/customers-performance-dashboard-check.ps1',
    'volume, permission-gated revenue, permission-gated margin, service level, open issues, open tasks, disputes, claims, tender performance, and document compliance',
    '#scorecard',
    '#service-failures',
    '#risk',
    '#tasks',
    '#invoice-disputes',
    '#claims',
    '#tenders',
    '#documents',
    'adds no backend route, IBM deployment route, external publication route, or STLoads mutation path'
)) {
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer performance dashboard apiroutes: $Fragment"
    }
}

foreach ($Fragment in @(
    'frontend/src/pages/customers.rs',
    'docs/customers-performance-dashboard.md',
    'Customers performance dashboard contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer performance dashboard script: $Fragment"
    }
}

if ($CustomersTasks.IndexOf('Add customer performance dashboard.', [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing += 'completed customer performance dashboard task still present in customers.md'
}

if ($CustomersTasks.IndexOf('1. [ ] Add customer notification audit trail.', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'customers.md was not renumbered to customer notification audit trail as task 1'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers performance dashboard contract passed.'
