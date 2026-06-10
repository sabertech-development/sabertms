$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-hazmat-profile.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_hazmat_profile_store',
    'carrier_hazmat_assignment_readiness',
    'carrier_hazmat_directory_readiness',
    'carrier_hazmat_inspector_readiness',
    'carrier_hazmat_profile_audit'
)

$sourceTerms = @(
    'CarrierHazmatProfilePolicy',
    'CarrierHazmatProfile',
    'carrier_hazmat_profile_policies',
    'carrier_hazmat_assignment_blocked',
    'carrier_hazmat_profile_rows',
    'hazmat_capable',
    'certification_document_id',
    'certification_expires_at',
    'insurance_requirement',
    'driver_restrictions',
    'permitted_classes',
    'readiness_state',
    'assignment_blockers',
    'stable_error',
    'audit_operation',
    'carrier_hazmat_profile_contract_tracks_blocks_surfaces_and_audits'
) + $controls

$docTerms = @(
    'Carrier Hazmat Profile',
    'Track hazmat capability, certification documents, expiration dates, insurance requirements, driver restrictions, and permitted classes',
    'Prevent hazmat assignment when requirements are missing or expired',
    'Surface hazmat readiness in directory and inspector',
    'Audit hazmat profile changes',
    'carrier_hazmat_profile_incomplete',
    'carrier_hazmat_certification_expired',
    'carrier_hazmat_assignment_blocked',
    'carrier_hazmat_profile_audit_failed',
    'scripts/carriers-hazmat-profile-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier hazmat profile is documented in `docs/carriers-hazmat-profile.md`',
    'scripts/carriers-hazmat-profile-check.ps1',
    'CarrierHazmatProfilePolicy',
    'carrier_hazmat_profile_policies',
    'Track hazmat capability, certification documents, expiration dates, insurance requirements, driver restrictions, and permitted classes',
    'Prevent hazmat assignment when requirements are missing or expired',
    'Surface hazmat readiness in directory and inspector',
    'Audit hazmat profile changes'
) + $controls

$carrierRoutes = @(
    '/carriers','/carriers/:carrier_id','/carriers/:carrier_id/performance',
    'GET /api/carriers','GET /api/carriers/export','POST /api/carriers','POST /api/carriers/import','POST /api/carriers/import/validate',
    'GET /api/carriers/:id','PATCH /api/carriers/:id','GET /api/carriers/:id/contacts','POST /api/carriers/:id/contacts','PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/documents','POST /api/carriers/:id/documents','GET /api/carriers/:id/compliance','PUT /api/carriers/:id/compliance',
    'GET /api/carriers/:id/insurance','PUT /api/carriers/:id/insurance','GET /api/carriers/:id/authority','PUT /api/carriers/:id/authority',
    'GET /api/carriers/:id/lanes','POST /api/carriers/:id/lanes','PATCH /api/carriers/:id/lanes/:lane_id','GET /api/carriers/:id/performance',
    'GET /api/carriers/:id/rates','PUT /api/carriers/:id/rates','GET /api/carriers/:id/packet','PUT /api/carriers/:id/packet',
    'GET /api/carriers/:id/onboarding','POST /api/carriers/:id/onboarding/actions','GET /api/carriers/:id/approval','POST /api/carriers/:id/approval',
    'GET /api/carriers/:id/block','POST /api/carriers/:id/block','POST /api/carriers/:id/block/restore','POST /api/carriers/:id/restore',
    'GET /api/carriers/:id/load-history','GET /api/carriers/:id/tender-history','GET /api/carriers/:id/communication-history','GET /api/carriers/:id/tasks',
    'POST /api/carriers/:id/tasks','GET /api/carriers/:id/duplicate-candidates','POST /api/carriers/:id/duplicate-review','POST /api/carriers/:id/merge',
    'GET /api/carriers/:id/claims-incidents','PUT /api/carriers/:id/claims-incidents'
)

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier hazmat source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier hazmat documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier hazmat route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier hazmat profile is documented[\s\S]*?This hazmat profile pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier hazmat route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier hazmat route inventory entry: $route" } }

Write-Output "Carriers hazmat profile contract passed; route_count=$($carrierRoutes.Count)"
