$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-identity-verification.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_identity_verification_store',
    'carrier_identity_verification_onboarding_blockers',
    'carrier_identity_verification_override_approval',
    'carrier_identity_verification_permission_gate',
    'carrier_identity_verification_audit'
)

$sourceTerms = @(
    'CarrierIdentityVerificationPolicy',
    'CarrierIdentityVerification',
    'carrier_identity_verification_policies',
    'carrier_identity_verification_rows',
    'carrier_identity_verification_onboarding_blocked',
    'mc_dot_identity_verified',
    'authority_identity_verified',
    'contact_identity_verified',
    'remittance_identity_verified',
    'document_consistency_verified',
    'identity_mismatches',
    'override_approval_state',
    'verification_state',
    'stable_error',
    'audit_operation',
    'carrier_identity_verification_contract_verifies_blocks_overrides_and_audits'
) + $controls

$docTerms = @(
    'Carrier Identity Verification',
    'Verify MC/DOT identity, authority identity, contact identity, remittance identity, and document consistency',
    'Surface mismatches as onboarding blockers',
    'Require approval for identity mismatch override',
    'Audit identity verification',
    'carrier_identity_verification_update_failed',
    'carrier_identity_verification_onboarding_blocked',
    'carrier_identity_verification_override_approval_required',
    'carrier_identity_verification_permission_denied',
    'carrier_identity_verification_audit_failed',
    'scripts/carriers-identity-verification-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier identity verification is documented in `docs/carriers-identity-verification.md`',
    'scripts/carriers-identity-verification-check.ps1',
    'CarrierIdentityVerificationPolicy',
    'carrier_identity_verification_policies',
    'Verify MC/DOT identity, authority identity, contact identity, remittance identity, and document consistency',
    'Surface mismatches as onboarding blockers',
    'Require approval for identity mismatch override',
    'Audit identity verification'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier identity verification source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier identity verification documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier identity verification route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier identity verification is documented[\s\S]*?This identity verification pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier identity verification route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier identity verification route inventory entry: $route" } }

Write-Output "Carriers identity verification contract passed; route_count=$($carrierRoutes.Count)"
