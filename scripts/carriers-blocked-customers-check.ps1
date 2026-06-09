$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-blocked-customers.md'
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
    'carrier_blocked_customer_store',
    'carrier_blocked_customer_assignment_block',
    'carrier_blocked_customer_override_policy',
    'carrier_blocked_customer_override_reason',
    'carrier_blocked_customer_audit'
)

$sourceTerms = @(
    'CarrierBlockedCustomerPolicy',
    'CarrierBlockedCustomer',
    'carrier_blocked_customer_policies',
    'carrier_blocked_customers_block_assignment',
    'carrier_blocked_customer_rows',
    'customer_id',
    'customer_name',
    'block_reason',
    'effective_at',
    'expiration_at',
    'approver',
    'override_allowed',
    'override_reason_required',
    'assignment_blockers',
    'stable_error',
    'audit_operation',
    'carrier_blocked_customers_contract_stores_blocks_overrides_and_audits'
) + $controls

$docTerms = @(
    'Carrier Blocked Customers',
    'Store blocked customers, reason, effective date, expiration date, and approver',
    'Prevent carrier assignment to blocked customers',
    'Allow authorized override with reason when policy permits',
    'Audit block and override actions',
    'carrier_blocked_customer_assignment_blocked',
    'carrier_blocked_customer_override_reason_required',
    'carrier_blocked_customer_override_forbidden',
    'carrier_blocked_customer_audit_failed',
    'scripts/carriers-blocked-customers-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier blocked customers are documented in `docs/carriers-blocked-customers.md`',
    'scripts/carriers-blocked-customers-check.ps1',
    'CarrierBlockedCustomerPolicy',
    'carrier_blocked_customer_policies',
    'Store blocked customers, reason, effective date, expiration date, and approver',
    'Prevent carrier assignment to blocked customers',
    'Allow authorized override with reason when policy permits',
    'Audit block and override actions'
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
        throw "Missing carrier blocked customer source term: $term"
    }
}

foreach ($term in $docTerms) {
    if (-not $doc.Contains($term)) {
        throw "Missing carrier blocked customer documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing carrier blocked customer route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Carrier blocked customers are documented[\s\S]*?This blocked customers pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing carrier blocked customer route documentation section.'
}

foreach ($route in $carrierRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing carrier blocked customer route inventory entry: $route"
    }
}

Write-Output "Carriers blocked customers contract passed; route_count=$($carrierRoutes.Count)"
