$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0182_customer_bulk_actions.sql'
$DocsPath = Join-Path $Root 'docs/customers-bulk-actions.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredBackendTerms = @(
    'POST /api/customers/bulk-actions/preview',
    'POST /api/customers/bulk-actions/execute',
    'CustomerBulkActionRequest',
    'CustomerBulkActionExecuteRequest',
    'CustomerBulkActionRunRecord',
    'CustomerBulkActionResponse',
    'preview_customer_bulk_action',
    'execute_customer_bulk_action_request',
    'validate_customer_bulk_action_request',
    'customer_require_bulk_action_permission',
    'fetch_customer_bulk_action_customers',
    'insert_customer_bulk_action_preview',
    'fetch_customer_bulk_action_preview',
    'execute_customer_bulk_action',
    'customer_bulk_action_preview_sets',
    'customer_bulk_action_conflict',
    'customer_bulk_action_audit_event',
    'require_customer_idempotency(',
    'require_customer_csrf(&headers)',
    'preview_token',
    'preview_required',
    'affected_customer_ids',
    'skipped_customer_ids',
    'conflict_summary',
    'audit_every_affected_customer_id',
    'customer_bulk_action_preview_required',
    'customer_bulk_action_conflict'
)

$RequiredFrontendTerms = @(
    'CustomerBulkActionControl',
    'customer_bulk_action_controls',
    'owner_assignment',
    'status_update',
    'archive',
    'export',
    'service_rule_update',
    'document_requirement_update',
    'POST /api/customers/bulk-actions/preview',
    'POST /api/customers/bulk-actions/execute',
    'missing_customer_bulk_action_preview_token',
    'customer_bulk_action_preview_required',
    'customer_bulk_action_conflict'
)

$RequiredMigrationTerms = @(
    'customer_bulk_action_runs',
    'preview_token',
    'requested_customer_ids',
    'affected_customer_ids',
    'skipped_customer_ids',
    'conflict_summary',
    'owner_assignment',
    'status_update',
    'archive',
    'export',
    'service_rule_update',
    'document_requirement_update',
    'customer_bulk_action_runs_company_preview_token_idx'
)

$RequiredDocTerms = @(
    'Customer Bulk Actions',
    'preview-then-execute workflow',
    'Supported Actions',
    'Preview Gate',
    'Conflict Policy',
    'Audit Requirements',
    'audit_every_affected_customer_id=true',
    'scripts/customers-bulk-actions-check.ps1'
)

$RequiredRouteTerms = @(
    'POST /api/customers/bulk-actions/preview',
    'POST /api/customers/bulk-actions/execute',
    'request fields',
    'response fields',
    'permissions',
    'stable errors',
    'audit requirements',
    'route dependencies'
)

$RequiredScriptTerms = @(
    'backend/src/api/customers.rs',
    'frontend/src/pages/customers.rs',
    'backend/migrations/0182_customer_bulk_actions.sql',
    'docs/customers-bulk-actions.md',
    'Customers bulk actions contract passed.'
)

$Missing = @()
foreach ($Term in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend missing: $Term"
    }
}
foreach ($Term in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend missing: $Term"
    }
}
foreach ($Term in $RequiredMigrationTerms) {
    if ($Migration.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "migration missing: $Term"
    }
}
foreach ($Term in $RequiredDocTerms) {
    if ($Docs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs missing: $Term"
    }
}
foreach ($Term in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "route docs missing: $Term"
    }
    if ($Routes.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes missing: $Term"
    }
}
foreach ($Term in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "script source missing: $Term"
    }
}

if ($Docs.IndexOf('IBM deployment route', [StringComparison]::OrdinalIgnoreCase) -lt 0 -or
    $Docs.IndexOf('STLoads mutation path', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'docs missing no IBM/STLoads statement'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers bulk actions contract passed.'
