$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0196_customer_field_change_history.sql'
$DocsPath = Join-Path $Root 'docs/customers-field-change-history.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'
$RollbackPath = Join-Path $Root 'docs/migration-rollback-classification.md'
$ManifestPath = Join-Path $Root 'docs/migration-manifest.sha256'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$Rollback = Get-Content -Raw -LiteralPath $RollbackPath
$Manifest = Get-Content -Raw -LiteralPath $ManifestPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'create table if not exists customer_field_change_history',
    'customer_id uuid not null references customers(id) on delete cascade',
    'field_name text not null',
    'previous_value text',
    'new_value text',
    'actor_email text',
    'changed_at timestamptz not null default now()',
    'route text not null',
    'operation text not null',
    'reason text',
    'correlation_id text',
    'idempotency_key text',
    'idx_customer_field_change_history_customer_time',
    'idx_customer_field_change_history_field_time',
    'idx_customer_field_change_history_idempotency'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer field change history migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/change-history',
    'CustomerFieldChangeHistoryRecord',
    'CustomerFieldChangeHistoryResponse',
    'field_change_history: Vec<CustomerFieldChangeHistoryRecord>',
    'fetch_customer_field_change_history',
    'insert_customer_field_change_history',
    'redact_customer_field_change_history',
    'customer_change_history_field_allowed',
    'customer_update_change_reason',
    'customer_change_history_query_failed',
    'customer_change_history_write_failed',
    'previous_value',
    'new_value',
    'actor_email',
    'changed_at',
    'reason',
    'customer_field_change_history_contract_stores_route_actor_reason_and_redacts_values',
    'customer_field_change_history_redacts_sensitive_previous_and_new_values'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer field change history backend: $Fragment"
    }
}

foreach ($Fragment in @(
    '("change-history", "Change History")',
    'CustomerFieldChangeHistoryRecord',
    'field_change_history: Vec<CustomerFieldChangeHistoryRecord>',
    'customer_field_change_history_table_rows',
    'customer_change_history_value',
    'Restricted',
    'GET /api/customers/:id/change-history',
    'customer_change_history_query_failed'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer field change history frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Field Change History',
    'backend/migrations/0196_customer_field_change_history.sql',
    'PATCH /api/customers/:id',
    'GET /api/customers/:id/change-history',
    'previous value',
    'new value',
    'actor',
    'timestamp',
    'route',
    'reason',
    'value_redacted',
    'scripts/customers-field-change-history-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer field change history docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/change-history',
    'field-level change history',
    'previous value',
    'new value',
    'customer_change_history_query_failed',
    'customer_field_change_history'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs field change history: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes field change history: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0196_customer_field_change_history.sql',
    'compensating',
    'required before customer field change history deploy',
    'Preserve tenant-scoped customer field change history'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer field change history rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0196_customer_field_change_history.sql',
    'docs/customers-field-change-history.md',
    'Customers field change history contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer field change history script: $Fragment"
    }
}

if ($Manifest.IndexOf('backend/migrations/0196_customer_field_change_history.sql', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'customer field change history migration manifest entry'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers field change history contract passed.'
