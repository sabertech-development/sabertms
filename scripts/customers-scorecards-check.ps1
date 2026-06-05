$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0172_customer_scorecards.sql'
$RevenueMigrationPath = Join-Path $Root 'backend/migrations/0184_customer_scorecard_revenue.sql'
$DocsPath = Join-Path $Root 'docs/customers-scorecards.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$RevenueMigration = Get-Content -Raw -LiteralPath $RevenueMigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'create table if not exists customer_scorecards',
    'company_name text not null',
    'customer_id uuid not null references customers(id) on delete cascade',
    'on_time_pickup_pct numeric',
    'on_time_delivery_pct numeric',
    'tender_acceptance_pct numeric',
    'claim_rate_pct numeric',
    'billing_dispute_rate_pct numeric',
    'margin_pct numeric',
    'shipment_volume bigint not null default 0',
    'service_sla_pct numeric',
    'customer_scorecards_period_check',
    'customer_scorecards_company_customer_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer scorecard migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'alter table customer_scorecards',
    'add column if not exists revenue_amount numeric',
    'customer_scorecards_revenue_amount_idx'
)) {
    if ($RevenueMigration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer scorecard revenue migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerScorecardRecord',
    'CustomerScorecardRequest',
    'CustomerScorecardResponse',
    'GET /api/customers/:id/scorecard',
    'PUT /api/customers/:id/scorecard',
    'validate_customer_scorecard_request',
    'customer_scorecard_percentage',
    'customer_scorecard_margin_percentage',
    'revenue_amount',
    'fetch_customer_scorecard',
    'insert_customer_scorecard',
    'redact_customer_scorecard_financial_fields',
    'customer_can_view_rate_fields',
    'customer_scorecard_financial_forbidden',
    'customer_scorecard_update',
    'customer_scorecard_validation_calculates_operational_metrics_and_rejects_bad_counts',
    'customer_scorecard_route_contract_calculates_redacts_and_audits'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer scorecard backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerScorecardRecord',
    'scorecard: CustomerScorecardRecord',
    '("scorecard", "Scorecard")',
    'id: "scorecard"',
    'scorecard_percentage_value',
    'customer_scorecard_margin_value',
    'customer_scorecard_revenue_value',
    'financial_restricted',
    'invalid_customer_scorecard_period',
    'invalid_customer_scorecard_count',
    'invalid_customer_scorecard_revenue',
    'customer_scorecard_financial_forbidden',
    'GET /api/customers/:id/scorecard',
    'PUT /api/customers/:id/scorecard'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer scorecard frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Scorecards',
    'backend/migrations/0172_customer_scorecards.sql',
    'backend/migrations/0184_customer_scorecard_revenue.sql',
    'GET /api/customers/:id/scorecard',
    'PUT /api/customers/:id/scorecard',
    'on-time pickup',
    'on-time delivery',
    'tender acceptance',
    'claim rate',
    'billing dispute rate',
    'margin percentage',
    'revenue visibility',
    'shipment volume',
    'service SLA',
    'financial_restricted: true',
    'customer_scorecard_update',
    'scripts/customers-scorecards-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer scorecard docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/scorecard',
    'PUT /api/customers/:id/scorecard',
    'customer_scorecard_financial_forbidden',
    'customer_scorecard_update',
    'permission-gated margin',
    'permission-gated revenue',
    'customer scorecards'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs scorecard: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes scorecard: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0172_customer_scorecards.sql',
    'backend/migrations/0184_customer_scorecard_revenue.sql',
    'compensating',
    'required before customer scorecard deploy',
    'Preserve tenant-scoped scorecard snapshots'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer scorecard rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0172_customer_scorecards.sql',
    'docs/customers-scorecards.md',
    'Customers scorecards contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer scorecard script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers scorecards contract passed.'
