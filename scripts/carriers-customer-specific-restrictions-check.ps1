$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-customer-specific-restrictions.md'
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
    'carrier_customer_restriction_store',
    'carrier_customer_restriction_assignment_evaluation',
    'carrier_customer_restriction_loads_blocker',
    'carrier_customer_restriction_new_load_blocker',
    'carrier_customer_restriction_audit'
)

$sourceTerms = @(
    'CarrierCustomerSpecificRestrictionPolicy',
    'CarrierCustomerSpecificRestriction',
    'carrier_customer_specific_restriction_policies',
    'carrier_customer_restrictions_block_assignment',
    'carrier_customer_specific_restriction_rows',
    'customer_id',
    'customer_name',
    'restriction_state',
    'approval_requirement',
    'compliance_requirement',
    'service_rules',
    'assignment_blockers',
    'override_allowed',
    'stable_error',
    'audit_operation',
    'carrier_customer_specific_restrictions_contract_stores_evaluates_surfaces_and_audits'
) + $controls

$docTerms = @(
    'Carrier Customer-Specific Restrictions',
    'Store customer-specific carrier restrictions, approval requirements, compliance requirements, and service rules',
    'Evaluate restrictions during carrier assignment',
    'Surface blockers in Loads and New Load',
    'Audit restriction changes',
    'carrier_customer_restriction_blocked',
    'carrier_customer_restriction_approval_required',
    'carrier_customer_restriction_compliance_required',
    'carrier_customer_restriction_audit_failed',
    'scripts/carriers-customer-specific-restrictions-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier customer-specific restrictions are documented in `docs/carriers-customer-specific-restrictions.md`',
    'scripts/carriers-customer-specific-restrictions-check.ps1',
    'CarrierCustomerSpecificRestrictionPolicy',
    'carrier_customer_specific_restriction_policies',
    'Store customer-specific carrier restrictions, approval requirements, compliance requirements, and service rules',
    'Evaluate restrictions during carrier assignment',
    'Surface blockers in Loads and New Load',
    'Audit restriction changes'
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
        throw "Missing carrier customer restriction source term: $term"
    }
}

foreach ($term in $docTerms) {
    if (-not $doc.Contains($term)) {
        throw "Missing carrier customer restriction documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing carrier customer restriction route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Carrier customer-specific restrictions are documented[\s\S]*?This customer-specific restrictions pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing carrier customer restriction route documentation section.'
}

foreach ($route in $carrierRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing carrier customer restriction route inventory entry: $route"
    }
}

Write-Output "Carriers customer-specific restrictions contract passed; route_count=$($carrierRoutes.Count)"
