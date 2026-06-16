$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$SourcePath = Join-Path $Root 'backend/src/api/locations.rs'
$DocPath = Join-Path $Root 'docs/locations-privacy-security-review.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

foreach ($Path in @($SourcePath, $DocPath, $RoutesPath)) {
    if (-not (Test-Path -LiteralPath $Path)) { throw "Missing required file: $Path" }
}

$Source = Get-Content -LiteralPath $SourcePath -Raw
$Doc = Get-Content -LiteralPath $DocPath -Raw
$Routes = Get-Content -LiteralPath $RoutesPath -Raw

$Controls = @(
    'location_privacy_security_restricted_fields_review',
    'location_privacy_security_field_redaction',
    'location_privacy_security_export_redaction',
    'location_privacy_security_audit_secret_safety',
    'location_privacy_security_production_signoff',
    'location_privacy_security_route_impact'
)

$Checks = @(
    'precise location review',
    'restricted instructions review',
    'gate/security fields review',
    'credential references review',
    'contacts review',
    'geofence events review',
    'customer/carrier links review',
    'audit log secret safety',
    'production security signoff'
)

$StableErrors = @(
    'location_privacy_security_restricted_field_review_missing',
    'location_privacy_security_field_redaction_missing',
    'location_privacy_security_export_redaction_missing',
    'location_privacy_security_audit_secret_leak',
    'location_privacy_security_signoff_missing',
    'location_privacy_security_route_impact_missing'
)

$SourceTerms = @(
    'LocationPrivacySecurityReviewPolicy',
    'LocationPrivacySecurityReviewCheck',
    'location_privacy_security_review_policies',
    'location_privacy_security_review_checks',
    'location_privacy_security_review_rows',
    'location_privacy_security_check_blocks_release',
    'location_privacy_security_contract_covers_restricted_fields_redaction_audit_and_signoff',
    'review_key',
    'review_area',
    'restricted_fields',
    'redaction_rule',
    'export_rule',
    'audit_safety_rule',
    'signoff_required',
    'production_blocker',
    'route_impact'
) + $Controls + $Checks + $StableErrors

$DocTerms = @(
    'Location Privacy And Security Review',
    'Review precise location, restricted instructions, gate/security fields, credential references, contacts, geofence events, and customer/carrier links',
    'Verify field-level redaction and export redaction',
    'Verify audit logs do not expose secrets or restricted values',
    'Require signoff before production release',
    'scripts/locations-privacy-security-review-check.ps1',
    'Locations privacy/security review contract passed.'
) + $Controls + $Checks + $StableErrors

$RouteTerms = @(
    'Location privacy and security review is documented in `docs/locations-privacy-security-review.md`',
    'scripts/locations-privacy-security-review-check.ps1',
    'LocationPrivacySecurityReviewPolicy',
    'LocationPrivacySecurityReviewCheck',
    'location_privacy_security_review_policies',
    'location_privacy_security_review_checks',
    'location_privacy_security_review_rows',
    'Review precise location, restricted instructions, gate/security fields, credential references, contacts, geofence events, and customer/carrier links',
    'Verify field-level redaction and export redaction',
    'Verify audit logs do not expose secrets or restricted values',
    'Require signoff before production release',
    'Locations privacy/security review contract passed.'
) + $Controls + $Checks + $StableErrors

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

if ($LocationRoutes.Count -ne 51) { throw "Expected 51 Location routes, found $($LocationRoutes.Count)" }

foreach ($Term in $SourceTerms) { if (-not $Source.Contains($Term)) { throw "Missing Location privacy/security source term: $Term" } }
foreach ($Term in $DocTerms) { if (-not $Doc.Contains($Term)) { throw "Missing Location privacy/security documentation term: $Term" } }
foreach ($Term in $RouteTerms) { if (-not $Routes.Contains($Term)) { throw "Missing Location privacy/security route documentation term: $Term" } }

$RouteSection = [regex]::Match($Routes, 'Location privacy and security review is documented[\s\S]*?This location privacy and security review pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.').Value
if ([string]::IsNullOrWhiteSpace($RouteSection)) { throw 'Missing Location privacy/security route documentation section.' }

foreach ($Route in $LocationRoutes) {
    if (-not $RouteSection.Contains($Route)) { throw "Missing Location privacy/security route inventory entry: $Route" }
}

Write-Output "Locations privacy/security review contract passed; route_count=$($LocationRoutes.Count)"
