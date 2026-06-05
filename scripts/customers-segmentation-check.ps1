$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0203_customer_segments.sql'
$DocsPath = Join-Path $Root 'docs/customers-segmentation.md'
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
    'create table if not exists customer_segments',
    'customer_id uuid not null references customers(id) on delete cascade',
    'segment_type text not null',
    'strategic',
    'transactional',
    'high_touch',
    'enterprise',
    'inactive',
    'at_risk',
    'custom',
    'service_rule_ids uuid[] not null default',
    'automation_rule_ids uuid[] not null default',
    'saved_view_key text',
    'customer_segments_type_check',
    'customer_segments_custom_name_check',
    'customer_segments_company_customer_segment_unique',
    'idx_customer_segments_filter',
    'idx_customer_segments_saved_view',
    'idx_customer_segments_service_rules',
    'idx_customer_segments_automation_rules'
)) {
    if ($Migration.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer segmentation migration: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/segments',
    'PUT /api/customers/:id/segments',
    'segment: Option<String>',
    'saved_view: Option<String>',
    'CustomerSegmentRecord',
    'CustomerSegmentRequest',
    'CustomerSegmentsRequest',
    'CustomerSegmentsResponse',
    'segments: Vec<CustomerSegmentRecord>',
    'validate_customer_segments_request',
    'normalize_customer_segment_type',
    'customer_segment_from_saved_view',
    'fetch_customer_segments',
    'replace_customer_segments',
    'write_customer_segments_audit',
    'customer_segments_audit_event',
    'customer_segments_update',
    'customer_segments_query_failed',
    'customer_segments_update_failed',
    'customer_segments_audit_failed',
    'customer_segments_contract_supports_filters_saved_views_rule_links_and_audit',
    'customer_segments_validation_normalizes_segments_saved_views_and_rule_links',
    'customer_segments_audit_records_rule_links_and_saved_view_changes'
)) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer segmentation backend: $Fragment"
    }
}

foreach ($Fragment in @(
    '("segments", "Segments")',
    'CustomerSegmentRecord',
    'segments: Vec<CustomerSegmentRecord>',
    'CUSTOMER_SEGMENT_FILTERS',
    'CUSTOMER_SAVED_VIEW_FILTERS',
    'customer_segment_table_rows',
    'customer_segment_rule_summary',
    'GET /api/customers/:id/segments',
    'PUT /api/customers/:id/segments',
    'segment',
    'saved_view'
)) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer segmentation frontend: $Fragment"
    }
}

foreach ($Fragment in @(
    'Customer Segmentation',
    'backend/migrations/0203_customer_segments.sql',
    'GET /api/customers?segment={segment}',
    'GET /api/customers?saved_view={saved_view}',
    'GET /api/customers/:id/segments',
    'PUT /api/customers/:id/segments',
    'Strategic',
    'Transactional',
    'High touch',
    'Enterprise',
    'Inactive',
    'At risk',
    'custom',
    'service_rule_ids',
    'automation_rule_ids',
    'customer_segments_update',
    'scripts/customers-segmentation-check.ps1'
)) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer segmentation docs: $Fragment"
    }
}

foreach ($Fragment in @(
    'GET /api/customers/:id/segments',
    'PUT /api/customers/:id/segments',
    'segment',
    'saved_view',
    'customer_segments',
    'customer_segments_query_failed',
    'customer_segments_update',
    'service rule',
    'automation rule'
)) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs segmentation: $Fragment"
    }
    if ($ApiRoutes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes segmentation: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0203_customer_segments.sql',
    'compensating',
    'required before customer segmentation deploy',
    'Preserve tenant-scoped customer segments'
)) {
    if ($Rollback.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer segmentation rollback classification: $Fragment"
    }
}

foreach ($Fragment in @(
    'backend/migrations/0203_customer_segments.sql',
    'docs/customers-segmentation.md',
    'Customers segmentation contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer segmentation script: $Fragment"
    }
}

if ($Manifest.IndexOf('backend/migrations/0203_customer_segments.sql', [StringComparison]::OrdinalIgnoreCase) -lt 0) {
    $Missing += 'customer segmentation migration manifest entry'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers segmentation contract passed.'
