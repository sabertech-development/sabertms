$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-privacy-security-review.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_privacy_security_restricted_fields_review',
    'carrier_privacy_security_field_redaction',
    'carrier_privacy_security_export_redaction',
    'carrier_privacy_security_audit_secret_safety',
    'carrier_privacy_security_production_signoff',
    'carrier_privacy_security_route_impact'
)

$checks = @(
    'tax field review',
    'banking and remittance review',
    'contact redaction review',
    'fraud, claim, incident, and risk-note review',
    'rate and document redaction review',
    'export redaction review',
    'audit log secret safety',
    'production security signoff'
)

$sourceTerms = @(
    'CarrierPrivacySecurityReviewPolicy',
    'CarrierPrivacySecurityReviewCheck',
    'carrier_privacy_security_review_policies',
    'carrier_privacy_security_review_checks',
    'carrier_privacy_security_review_rows',
    'carrier_privacy_security_check_blocks_release',
    'carrier_privacy_security_contract_covers_restricted_fields_redaction_audit_and_signoff',
    'review_key',
    'review_area',
    'restricted_fields',
    'redaction_rule',
    'export_rule',
    'audit_safety_rule',
    'signoff_required',
    'production_blocker',
    'route_impact',
    'carrier_privacy_security_restricted_field_review_missing',
    'carrier_privacy_security_field_redaction_missing',
    'carrier_privacy_security_export_redaction_missing',
    'carrier_privacy_security_audit_secret_leak',
    'carrier_privacy_security_signoff_missing',
    'carrier_privacy_security_route_impact_missing'
) + $controls + $checks

$docTerms = @(
    'Carrier Privacy And Security Review',
    'Review tax, banking, remittance, contact, fraud, claim, incident, risk-note, rate, and document fields',
    'Verify field-level redaction and export redaction',
    'Verify audit logs do not expose secrets or restricted values',
    'Require signoff before production release',
    'carrier_privacy_security_restricted_field_review_missing',
    'carrier_privacy_security_field_redaction_missing',
    'carrier_privacy_security_export_redaction_missing',
    'carrier_privacy_security_audit_secret_leak',
    'carrier_privacy_security_signoff_missing',
    'carrier_privacy_security_route_impact_missing',
    'scripts/carriers-privacy-security-review-check.ps1'
) + $controls + $checks

$routeTerms = @(
    'Carrier privacy and security review is documented in `docs/carriers-privacy-security-review.md`',
    'scripts/carriers-privacy-security-review-check.ps1',
    'CarrierPrivacySecurityReviewPolicy',
    'carrier_privacy_security_review_policies',
    'Review tax, banking, remittance, contact, fraud, claim, incident, risk-note, rate, and document fields',
    'Verify field-level redaction and export redaction',
    'Verify audit logs do not expose secrets or restricted values',
    'Require signoff before production release'
) + $controls + $checks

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier privacy/security source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier privacy/security documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier privacy/security route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier privacy and security review is documented[\s\S]*?This privacy and security review pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier privacy/security route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier privacy/security route inventory entry: $route" } }

Write-Output "Carriers privacy/security review contract passed; route_count=$($carrierRoutes.Count)"
