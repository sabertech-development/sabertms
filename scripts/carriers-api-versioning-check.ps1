$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-api-versioning.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing required file: $path"
    }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$contracts = @(
    'carrier_list_response_v1',
    'carrier_detail_response_v1',
    'carrier_export_response_v1',
    'carrier_section_response_v1',
    'carrier_mutation_response_v1',
    'carrier_legacy_compatibility_v1'
)

$sourceTerms = @(
    'CARRIER_API_CONTRACT_VERSION',
    'carriers.v1',
    'CarrierApiVersionContract',
    'carrier_api_version_contracts',
    'carrier_default_contract_version',
    'contract_version',
    'supported_fields',
    'deprecated_fields',
    'backward_compatibility',
    'stable_error',
    'carrier_api_versioning_contract_preserves_v1_and_legacy_payloads'
) + $contracts

$docTerms = @(
    'Carrier API Versioning',
    'Version carrier API response contracts',
    'supported fields',
    'deprecated fields',
    'Preserve backward compatibility for active integrations',
    'contract_version',
    'carriers.v1',
    'carrier_contract_version_missing',
    'carrier_contract_version_unsupported',
    'scripts/carriers-api-versioning-check.ps1'
) + $contracts

$routeTerms = @(
    'Carrier API versioning is documented in `docs/carriers-api-versioning.md`',
    'scripts/carriers-api-versioning-check.ps1',
    'CarrierApiVersionContract',
    'carrier_api_version_contracts',
    'Version carrier API response contracts',
    'Document supported and deprecated fields',
    'Preserve backward compatibility for active integrations',
    'contract_version',
    'carriers.v1'
) + $contracts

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
        throw "Missing carrier API versioning source term: $term"
    }
}

foreach ($term in $docTerms) {
    if (-not $doc.Contains($term)) {
        throw "Missing carrier API versioning documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing carrier API versioning route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Carrier API versioning is documented[\s\S]*?This API versioning pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing carrier API versioning route documentation section.'
}

foreach ($route in $carrierRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing carrier API versioning route inventory entry: $route"
    }
}

Write-Output "Carriers API versioning contract passed; route_count=$($carrierRoutes.Count)"
