$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $root 'docs/shippers-privacy-security-review.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'shipper_privacy_security_review_scope',
    'shipper_privacy_security_field_redaction',
    'shipper_privacy_security_export_redaction',
    'shipper_privacy_security_audit_safety',
    'shipper_privacy_security_signoff',
    'shipper_privacy_security_route_impact'
)

$areas = @(
    'restricted instructions',
    'gate/security fields',
    'credential references',
    'contacts',
    'internal notes',
    'EDI/API mappings',
    'customer/carrier links',
    'field-level redaction',
    'export redaction',
    'audit logs'
)

$terms = @(
    'ShipperPrivacySecurityPolicy',
    'ShipperPrivacySecurityReviewItem',
    'shipper_privacy_security_policies',
    'shipper_privacy_security_review_items',
    'shipper_privacy_security_rows',
    'shipper_privacy_security_item_has_required_controls',
    'shipper_privacy_security_item_blocks_release',
    'review_key',
    'review_area',
    'sensitive_fields',
    'redaction_requirement',
    'export_redaction',
    'audit_safety',
    'signoff_role',
    'release_blocker',
    'route_impact',
    'shipper_privacy_security_review_missing',
    'shipper_privacy_security_redaction_missing',
    'shipper_privacy_security_export_redaction_missing',
    'shipper_privacy_security_audit_leak',
    'shipper_privacy_security_signoff_missing',
    'shipper_privacy_security_route_impact_missing',
    'docs/shippers-privacy-security-review.md',
    'scripts/shippers-privacy-security-check.ps1',
    'Shippers privacy security review contract passed.'
) + $controls + $areas

$docTerms = @(
    'Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links',
    'Verify field-level redaction and export redaction',
    'Verify audit logs do not expose secrets or restricted values',
    'Require signoff before production release'
) + $terms

$routeTerms = @(
    'Shipper privacy and security review is documented in `docs/shippers-privacy-security-review.md`',
    'scripts/shippers-privacy-security-check.ps1',
    'ShipperPrivacySecurityPolicy',
    'shipper_privacy_security_policies',
    'Review restricted instructions, gate/security fields, credential references, contacts, internal notes, EDI/API mappings, and customer/carrier links',
    'Verify field-level redaction and export redaction',
    'Verify audit logs do not expose secrets or restricted values',
    'Require signoff before production release'
) + $terms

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

foreach ($term in $terms) { if (-not $source.Contains($term)) { throw "Missing shipper privacy security source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing shipper privacy security documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing shipper privacy security route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Shipper privacy and security review is documented[\s\S]*?This privacy and security review pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing shipper privacy and security route documentation section.' }
foreach ($route in $shipperRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing shipper privacy security route inventory entry: $route" } }

Write-Output 'Shippers privacy security review contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
