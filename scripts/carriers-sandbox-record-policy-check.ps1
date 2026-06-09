$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-sandbox-record-policy.md'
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
    'carrier_sandbox_mark_record',
    'carrier_sandbox_default_production_view',
    'carrier_sandbox_production_load_block',
    'carrier_sandbox_export_block',
    'carrier_sandbox_assignment_block',
    'carrier_sandbox_compliance_automation_block',
    'carrier_sandbox_payment_workflow_block',
    'carrier_sandbox_customer_notification_block',
    'carrier_sandbox_audit'
)

$sourceTerms = @(
    'CarrierSandboxRecordPolicy',
    'CarrierSandboxSummary',
    'carrier_sandbox_record_policies',
    'carrier_is_sandbox_record',
    'carrier_default_production_view_allows_row',
    'carrier_sandbox_rows',
    'sandbox_record',
    'test_record',
    'sandbox_reason',
    'sandbox_owner',
    'sandbox_created_at',
    'sandbox_created_by',
    'production_blocked_actions',
    'stable_error',
    'audit_operation',
    'carrier_sandbox_record_policy_contract_marks_blocks_hides_and_audits'
) + $controls

$docTerms = @(
    'Carrier Sandbox Record Policy',
    'Mark sandbox and test carrier records explicitly',
    'Prevent sandbox carriers from production loads, exports, assignments, compliance automations, payment workflows, and customer notifications',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'carrier_sandbox_record_blocked',
    'carrier_sandbox_default_excludes_record',
    'carrier_sandbox_record_policy_update',
    'scripts/carriers-sandbox-record-policy-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier sandbox record policy is documented in `docs/carriers-sandbox-record-policy.md`',
    'scripts/carriers-sandbox-record-policy-check.ps1',
    'CarrierSandboxRecordPolicy',
    'carrier_sandbox_record_policies',
    'Mark sandbox and test carrier records explicitly',
    'Prevent sandbox carriers from production loads, exports, assignments, compliance automations, payment workflows, and customer notifications',
    'Hide sandbox records from default production views',
    'Audit sandbox record creation and use',
    'sandbox_record',
    'test_record'
) + $controls

$carrierRoutes = @(
    '/carriers',
    '/carriers/:carrier_id',
    '/carriers/:carrier_id/performance',
    'GET /api/carriers',
    'GET /api/carriers/export',
    'POST /api/carriers',
    'POST /api/carriers/import',
    'POST /api/carriers/import/validate',
    'GET /api/carriers/:id',
    'PATCH /api/carriers/:id',
    'GET /api/carriers/:id/contacts',
    'POST /api/carriers/:id/contacts',
    'PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents',
    'POST /api/carriers/:id/documents',
    'GET /api/carriers/:id/compliance',
    'PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance',
    'PUT /api/carriers/:id/insurance',
    'GET /api/carriers/:id/authority',
    'PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes',
    'POST /api/carriers/:id/lanes',
    'PATCH /api/carriers/:id/lanes/:lane_id',
    'GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates',
    'PUT /api/carriers/:id/rates',
    'GET /api/carriers/:id/packet',
    'PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding',
    'POST /api/carriers/:id/onboarding/actions',
    'GET /api/carriers/:id/approval',
    'POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block',
    'POST /api/carriers/:id/block',
    'POST /api/carriers/:id/block/restore',
    'POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history',
    'GET /api/carriers/:id/tender-history',
    'GET /api/carriers/:id/communication-history',
    'GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks',
    'GET /api/carriers/:id/duplicate-candidates',
    'POST /api/carriers/:id/duplicate-review',
    'POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents',
    'PUT /api/carriers/:id/claims-incidents'
)

foreach ($term in $sourceTerms) {
    if (-not $source.Contains($term)) {
        throw "Missing carrier sandbox policy source term: $term"
    }
}

foreach ($term in $docTerms) {
    if (-not $doc.Contains($term)) {
        throw "Missing carrier sandbox policy documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing carrier sandbox policy route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Carrier sandbox record policy is documented[\s\S]*?This sandbox record policy pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing carrier sandbox policy route documentation section.'
}

foreach ($route in $carrierRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing carrier sandbox policy route inventory entry: $route"
    }
}

Write-Output "Carriers sandbox record policy contract passed; route_count=$($carrierRoutes.Count)"
