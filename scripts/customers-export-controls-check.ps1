$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$DocsPath = Join-Path $Root 'docs/customers-export-controls.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$ApiRoutesPath = Join-Path $Root 'apiroutes.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$ApiRoutes = Get-Content -Raw -LiteralPath $ApiRoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$Missing = @()

foreach ($Fragment in @(
    'GET /api/customers/export',
    'customer_require_export_permission',
    'customer_export_controls_for_user',
    'customer_export_included_fields',
    'customer_export_restricted_groups',
    'redact_customer_export_record',
    'customer_export_redacted_fields',
    'customers_export_csv',
    'customer_export_audit_event',
    'fields_included',
    'redacted_fields',
    'restricted_groups',
    'redaction_controls_passed',
    'customer_export_redaction_control_failed',
    'customer_export_controls_block_sensitive_bypass_and_track_restricted_groups',
    'customer_export_csv_escapes_and_redacts_sensitive_fields',
    'customer_export_audit_records_active_filters_and_redaction_scope',
    'portal_access',
    'external_identifiers',
    'rate_fields'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer export controls backend: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/export',
    'customer_export_redaction_control_failed',
    'fields_included',
    'redacted_fields',
    'restricted_groups',
    'redaction_controls_passed',
    'customer_route_documentation_contract_covers_browser_and_api_routes'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer export controls frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Export Controls',
    'GET /api/customers/export',
    'customer_export_included_fields',
    'restricted contact',
    'financial',
    'credit',
    'rate',
    'portal',
    'identifier',
    'customer_export_redaction_control_failed',
    'customer_export',
    'fields_included',
    'redacted_fields',
    'restricted_groups',
    'redaction_controls_passed',
    'scripts/customers-export-controls-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer export controls docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/export',
    'customer_export_redaction_control_failed',
    'fields_included',
    'redacted_fields',
    'restricted_groups',
    'redaction_controls_passed',
    'customer export controls'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs export controls: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes export controls: $Fragment"
    }
}

foreach ($Fragment in @(
    'docs/customers-export-controls.md',
    'Customers export controls contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer export controls script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers export controls contract passed.'
