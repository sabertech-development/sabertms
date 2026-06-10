$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-sandbox-record-policy.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required file: $path"
    }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_sandbox_mark_record',
    'shipper_sandbox_default_production_view',
    'shipper_sandbox_production_load_block',
    'shipper_sandbox_export_block',
    'shipper_sandbox_pickup_automation_block',
    'shipper_sandbox_edi_api_mapping_block',
    'shipper_sandbox_customer_notification_block',
    'shipper_sandbox_audit'
)

$sourceTerms = @(
    'ShipperSandboxRecordPolicy',
    'ShipperSandboxSummary',
    'shipper_sandbox_record_policies',
    'shipper_is_sandbox_record',
    'shipper_default_production_view_allows_row',
    'shipper_sandbox_rows',
    'sandbox_record',
    'test_record',
    'sandbox_reason',
    'sandbox_owner',
    'sandbox_created_at',
    'sandbox_created_by',
    'production_blocked_actions',
    'stable_error',
    'audit_operation',
    'shipper_sandbox_record_policy_contract_marks_blocks_hides_and_audits'
) + $controls

$docTerms = @(
    'Shipper Sandbox Record Policy',
    'Mark sandbox and test shipper records explicitly',
    'Prevent sandbox shippers from production loads, exports, pickup automations, EDI/API mappings, and customer notifications',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'shipper_sandbox_reason_required',
    'shipper_sandbox_record_blocked',
    'shipper_sandbox_default_excludes_record',
    'shipper_sandbox_audit_failed',
    'shipper_sandbox_record_policy_update',
    'scripts/shippers-sandbox-record-policy-check.ps1'
) + $controls

$routeTerms = @(
    'Shipper sandbox record policy is documented in `docs/shippers-sandbox-record-policy.md`',
    'scripts/shippers-sandbox-record-policy-check.ps1',
    'ShipperSandboxRecordPolicy',
    'ShipperSandboxSummary',
    'shipper_sandbox_record_policies',
    'shipper_is_sandbox_record',
    'shipper_default_production_view_allows_row',
    'shipper_sandbox_rows',
    'Mark sandbox and test shipper records explicitly',
    'Prevent sandbox shippers from production loads, exports, pickup automations, EDI/API mappings, and customer notifications',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'sandbox_record',
    'test_record'
) + $controls

$shipperRoutes = @(
    'GET /api/shippers',
    'POST /api/shippers',
    'GET /api/shippers/export',
    'POST /api/shippers/import',
    'POST /api/shippers/import/validate',
    'GET /api/shippers/:id',
    'PATCH /api/shippers/:id',
    'GET /api/shippers/:id/locations',
    'POST /api/shippers/:id/locations',
    'PATCH /api/shippers/:id/locations/:location_id',
    'GET /api/shippers/:id/geofences',
    'PUT /api/shippers/:id/geofences',
    'GET /api/shippers/:id/check-ins',
    'POST /api/shippers/:id/check-ins',
    'PATCH /api/shippers/:id/check-ins/:check_in_id',
    'GET /api/shippers/:id/load-history',
    'GET /api/shippers/:id/open-loads',
    'GET /api/shippers/:id/performance',
    'GET /api/shippers/:id/detention-analytics',
    'GET /api/shippers/:id/missed-pickups',
    'GET /api/shippers/:id/risk-flags',
    'GET /api/shippers/:id/data-quality',
    'GET /api/shippers/:id/block',
    'POST /api/shippers/:id/block',
    'POST /api/shippers/:id/block/restore',
    'GET /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review/complete',
    'GET /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive/restore',
    'GET /api/shippers/:id/duplicate-candidates',
    'POST /api/shippers/:id/duplicate-review',
    'POST /api/shippers/:id/merge',
    'GET /api/shippers/:id/tasks',
    'POST /api/shippers/:id/tasks',
    'GET /api/shippers/:id/pickup-rules',
    'PUT /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/appointment-rules',
    'PUT /api/shippers/:id/appointment-rules',
    'GET /api/shippers/:id/access-rules',
    'PUT /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/restricted-instructions',
    'PUT /api/shippers/:id/restricted-instructions',
    'GET /api/shippers/:id/commodity-rules',
    'PUT /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/packaging-rules',
    'PUT /api/shippers/:id/packaging-rules',
    'GET /api/shippers/:id/document-requirements',
    'PUT /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/documents',
    'PUT /api/shippers/:id/documents',
    'GET /api/shippers/:id/load-defaults',
    'PUT /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/required-reference-rules',
    'PUT /api/shippers/:id/required-reference-rules',
    'GET /api/shippers/:id/contacts',
    'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($term in $sourceTerms) {
    if (-not $source.Contains($term)) {
        throw "Missing shipper sandbox policy source term: $term"
    }
}

foreach ($term in $docTerms) {
    if (-not $doc.Contains($term)) {
        throw "Missing shipper sandbox policy documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing shipper sandbox policy route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Shipper sandbox record policy is documented[\s\S]*?This sandbox record policy pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing shipper sandbox policy route documentation section.'
}

foreach ($route in $shipperRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing shipper sandbox policy route inventory entry: $route"
    }
}

Write-Output 'Shippers sandbox record policy contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
