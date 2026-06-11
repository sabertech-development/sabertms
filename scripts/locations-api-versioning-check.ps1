$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-api-versioning.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing required file: $Path"
    }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Contracts = @(
    'location_list_response_v1',
    'location_detail_response_v1',
    'location_export_response_v1',
    'location_section_response_v1',
    'location_mutation_response_v1',
    'location_legacy_compatibility_v1'
)

$SourceTerms = @(
    'LOCATION_API_CONTRACT_VERSION',
    'locations.v1',
    'LocationApiVersionContract',
    'location_api_version_contracts',
    'location_default_contract_version',
    'contract_version',
    'supported_fields',
    'deprecated_fields',
    'backward_compatibility',
    'stable_error',
    'location_api_versioning_contract_preserves_v1_and_legacy_payloads'
) + $Contracts

$DocTerms = @(
    'Locations API Versioning',
    'Version location API response contracts',
    'Document supported and deprecated fields',
    'Preserve backward compatibility for active integrations',
    'Add contract tests for versioned responses',
    'contract_version',
    'locations.v1',
    'location_contract_version_missing',
    'location_contract_version_unsupported',
    'scripts/locations-api-versioning-check.ps1'
) + $Contracts

$RouteTerms = @(
    'Location API versioning is documented in `docs/locations-api-versioning.md`',
    'scripts/locations-api-versioning-check.ps1',
    'LocationApiVersionContract',
    'location_api_version_contracts',
    'Version location API response contracts',
    'Document supported and deprecated fields',
    'Preserve backward compatibility for active integrations',
    'Add contract tests for versioned responses',
    'contract_version',
    'locations.v1',
    'location_contract_version_missing',
    'location_contract_version_unsupported'
) + $Contracts

$LocationRoutes = @(
    'GET /api/locations?q={query}&limit={limit}', 'POST /api/locations', 'GET /api/locations/export',
    'POST /api/locations/import', 'POST /api/locations/import/validate', 'GET /api/locations/:id',
    'PATCH /api/locations/:id', 'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode', 'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags', 'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block', 'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore', 'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review', 'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive', 'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore', 'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks', 'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review', 'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers', 'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers', 'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history', 'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents', 'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions', 'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts', 'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id', 'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours', 'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar', 'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules', 'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules', 'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence', 'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

if ($LocationRoutes.Count -ne 51) {
    throw "Expected 51 Location routes, found $($LocationRoutes.Count)"
}

foreach ($Term in $SourceTerms) {
    if (-not $Source.Contains($Term)) { throw "Missing Location API versioning source term: $Term" }
}

foreach ($Term in $DocTerms) {
    if (-not $Doc.Contains($Term)) { throw "Missing Location API versioning documentation term: $Term" }
}

foreach ($Term in $RouteTerms) {
    if (-not $Routes.Contains($Term)) { throw "Missing Location API versioning route documentation term: $Term" }
}

foreach ($Term in @(
    'docs/locations-api-versioning.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Version location API response contracts',
    'Document supported and deprecated fields',
    'Preserve backward compatibility for active integrations',
    'Add contract tests for versioned responses',
    'Locations API versioning contract passed.'
)) {
    if ($ScriptSource.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        throw "Missing Location API versioning script term: $Term"
    }
}

$RouteSection = [regex]::Match($Routes, 'Location API versioning is documented[\s\S]*?This API versioning pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) {
    throw 'Missing Location API versioning route documentation section.'
}

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) {
        throw "Missing Location API versioning route inventory entry: $Route"
    }
}

Write-Output "Locations API versioning contract passed; route_count=$($LocationRoutes.Count)"
