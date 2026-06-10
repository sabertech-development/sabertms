$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-edi-api-tender-intake-mapping.md'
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
    'shipper_tender_intake_mapping_field_match',
    'shipper_tender_intake_mapping_pickup_location_match',
    'shipper_tender_intake_mapping_conflict_detection',
    'shipper_tender_intake_mapping_review_route',
    'shipper_tender_intake_mapping_audit'
)

$terms = @(
    'ShipperEdiApiTenderIntakeMappingPolicy',
    'ShipperEdiApiTenderIntakeMapping',
    'shipper_edi_api_tender_intake_mapping_policies',
    'shipper_edi_api_tender_intake_mapping_rows',
    'shipper_edi_api_tender_intake_mapping_requires_review',
    'inbound_shipper_name',
    'inbound_shipper_code',
    'mapped_shipper_id',
    'mapped_pickup_location_id',
    'mapping_state',
    'conflict_reasons',
    'review_route',
    'audit_state',
    'shipper_edi_api_tender_intake_mapping_contract_routes_failures_and_audits'
) + $controls

$docTerms = @(
    'Map inbound tender shipper fields to known shipper records and pickup locations',
    'Detect unknown, ambiguous, or conflicting shipper mappings',
    'Route mapping failures to EDI / Tenders review',
    'Audit mapping decisions',
    'shipper_tender_intake_mapping_unknown_shipper',
    'shipper_tender_intake_mapping_ambiguous_shipper',
    'shipper_tender_intake_mapping_conflict',
    'shipper_tender_intake_mapping_review_required',
    'shipper_tender_intake_mapping_audit_failed',
    'scripts/shippers-edi-api-tender-intake-mapping-check.ps1',
    'Shippers EDI/API tender intake mapping contract passed.'
) + $controls

$routeTerms = @(
    'Shipper EDI/API tender intake mapping is documented in `docs/shippers-edi-api-tender-intake-mapping.md`',
    'scripts/shippers-edi-api-tender-intake-mapping-check.ps1',
    'ShipperEdiApiTenderIntakeMappingPolicy',
    'ShipperEdiApiTenderIntakeMapping',
    'shipper_edi_api_tender_intake_mapping_policies',
    'shipper_edi_api_tender_intake_mapping_rows',
    'shipper_edi_api_tender_intake_mapping_requires_review',
    'Map inbound tender shipper fields to known shipper records and pickup locations',
    'Detect unknown, ambiguous, or conflicting shipper mappings',
    'Route mapping failures to EDI / Tenders review',
    'Audit mapping decisions',
    'Shippers EDI/API tender intake mapping contract passed.'
) + $controls

$shipperRoutes = @(
    'GET /api/shippers','POST /api/shippers','GET /api/shippers/export','POST /api/shippers/import','POST /api/shippers/import/validate','GET /api/shippers/:id','PATCH /api/shippers/:id','GET /api/shippers/:id/locations','POST /api/shippers/:id/locations','PATCH /api/shippers/:id/locations/:location_id','GET /api/shippers/:id/geofences','PUT /api/shippers/:id/geofences','GET /api/shippers/:id/check-ins','POST /api/shippers/:id/check-ins','PATCH /api/shippers/:id/check-ins/:check_in_id','GET /api/shippers/:id/load-history','GET /api/shippers/:id/open-loads','GET /api/shippers/:id/performance','GET /api/shippers/:id/detention-analytics','GET /api/shippers/:id/missed-pickups','GET /api/shippers/:id/risk-flags','GET /api/shippers/:id/data-quality','GET /api/shippers/:id/block','POST /api/shippers/:id/block','POST /api/shippers/:id/block/restore','GET /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review','POST /api/shippers/:id/needs-review/complete','GET /api/shippers/:id/archive','POST /api/shippers/:id/archive','POST /api/shippers/:id/archive/restore','GET /api/shippers/:id/duplicate-candidates','POST /api/shippers/:id/duplicate-review','POST /api/shippers/:id/merge','GET /api/shippers/:id/tasks','POST /api/shippers/:id/tasks','GET /api/shippers/:id/pickup-rules','PUT /api/shippers/:id/pickup-rules','GET /api/shippers/:id/appointment-rules','PUT /api/shippers/:id/appointment-rules','GET /api/shippers/:id/access-rules','PUT /api/shippers/:id/access-rules','GET /api/shippers/:id/restricted-instructions','PUT /api/shippers/:id/restricted-instructions','GET /api/shippers/:id/commodity-rules','PUT /api/shippers/:id/commodity-rules','GET /api/shippers/:id/packaging-rules','PUT /api/shippers/:id/packaging-rules','GET /api/shippers/:id/document-requirements','PUT /api/shippers/:id/document-requirements','GET /api/shippers/:id/documents','PUT /api/shippers/:id/documents','GET /api/shippers/:id/load-defaults','PUT /api/shippers/:id/load-defaults','GET /api/shippers/:id/required-reference-rules','PUT /api/shippers/:id/required-reference-rules','GET /api/shippers/:id/contacts','POST /api/shippers/:id/contacts','PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($term in $terms) {
    if (-not $source.Contains($term)) {
        throw "Missing shipper EDI/API tender intake mapping source term: $term"
    }
}

foreach ($term in ($terms + $docTerms)) {
    if (-not $doc.Contains($term)) {
        throw "Missing shipper EDI/API tender intake mapping documentation term: $term"
    }
}

foreach ($term in $routeTerms) {
    if (-not $routes.Contains($term)) {
        throw "Missing shipper EDI/API tender intake mapping route documentation term: $term"
    }
}

$routeSection = [regex]::Match($routes, 'Shipper EDI/API tender intake mapping is documented[\s\S]*?This EDI/API tender intake mapping pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) {
    throw 'Missing shipper EDI/API tender intake mapping route documentation section.'
}

foreach ($route in $shipperRoutes) {
    if (-not $routeSection.Contains($route)) {
        throw "Missing shipper EDI/API tender intake mapping route inventory entry: $route"
    }
}

Write-Output 'Shippers EDI/API tender intake mapping contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
