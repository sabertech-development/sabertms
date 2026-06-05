$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0177_customer_service_failures.sql'
$DocsPath = Join-Path $Root 'docs/customers-service-failures.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'create table if not exists customer_service_failures',
    'company_name text not null',
    'customer_id uuid not null references customers(id) on delete cascade',
    'load_id uuid references loads(id) on delete set null',
    'task_id uuid references tasks(id) on delete set null',
    'scorecard_id uuid references customer_scorecards(id) on delete set null',
    'failure_number text not null',
    'failure_type text not null',
    'root_cause text',
    'customer_facing_note text',
    'internal_note text',
    'customer_service_failures_status_check',
    'customer_service_failures_resolved_check',
    'customer_service_failures_company_customer_number_idx',
    'customer_service_failures_company_customer_status_idx'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer service failures migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerServiceFailureRecord',
    'CustomerServiceFailureRequest',
    'CustomerServiceFailuresRequest',
    'CustomerServiceFailuresResponse',
    'GET /api/customers/:id/service-failures',
    'PUT /api/customers/:id/service-failures',
    'validate_customer_service_failures_request',
    'normalize_customer_service_failure_status',
    'fetch_customer_service_failures',
    'replace_customer_service_failures',
    'write_customer_service_failures_audit',
    'customer_service_failures_audit_event',
    'customer_service_failures_update',
    'customer_service_failures_query_failed',
    'customer_service_failures_update_failed',
    'customer_service_failures_audit_failed',
    'customer_service_failures_validation_tracks_notes_and_rejects_bad_values',
    'customer_service_failures_route_contract_links_tasks_scorecards_and_audits'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer service failures backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'CustomerServiceFailureRecord',
    'service_failures: Vec<CustomerServiceFailureRecord>',
    '("service-failures", "Service Failures")',
    'customer_service_failure_table_rows',
    'customer_service_failure_links',
    'customer_service_failure_resolution_summary',
    'missing_customer_service_failure_number',
    'duplicate_customer_service_failure_number',
    'missing_customer_service_failure_type',
    'invalid_customer_service_failure_status',
    'invalid_customer_service_failure_resolution_date',
    'too_many_customer_service_failures',
    'GET /api/customers/:id/service-failures',
    'PUT /api/customers/:id/service-failures'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer service failures frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Service Failures',
    'backend/migrations/0177_customer_service_failures.sql',
    'GET /api/customers/:id/service-failures',
    'PUT /api/customers/:id/service-failures',
    'load',
    'task',
    'scorecard',
    'failure number',
    'failure type',
    'root cause',
    'owner',
    'resolution',
    'customer-facing note',
    'internal note',
    'customer_service_failures_update',
    'scripts/customers-service-failures-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer service failures docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/service-failures',
    'PUT /api/customers/:id/service-failures',
    'customer_service_failures_update',
    'customer-facing note',
    'internal note',
    'customer service failures'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs service failures: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes service failures: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0177_customer_service_failures.sql',
    'compensating',
    'required before customer service failures deploy',
    'Preserve tenant-scoped customer service failure workflow records'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer service failures rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0177_customer_service_failures.sql',
    'docs/customers-service-failures.md',
    'Customers service failures contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer service failures script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers service failures contract passed.'
