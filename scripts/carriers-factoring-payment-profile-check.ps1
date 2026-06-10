$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-factoring-payment-profile.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_payment_profile_store',
    'carrier_payment_profile_permission_gate',
    'carrier_payment_profile_accounting_link',
    'carrier_payment_profile_payment_hold',
    'carrier_payment_profile_audit'
)

$sourceTerms = @(
    'CarrierPaymentProfilePolicy',
    'CarrierPaymentProfile',
    'carrier_payment_profile_policies',
    'carrier_payment_profile_rows',
    'factoring_company',
    'remittance_profile',
    'payment_method',
    'payment_terms',
    'quick_pay_eligible',
    'payment_hold_state',
    'verification_state',
    'accounting_workflow_links',
    'stable_error',
    'audit_operation',
    'carrier_factoring_payment_profile_contract_tracks_gates_links_and_audits'
) + $controls

$docTerms = @(
    'Carrier Factoring and Payment Profile',
    'Track factoring company, remittance profile, payment method, payment terms, quick pay eligibility, payment hold state, and verification state',
    'Permission-gate payment and banking fields',
    'Link payment profile to accounting workflows',
    'Audit payment profile changes',
    'carrier_payment_profile_permission_denied',
    'carrier_payment_profile_update_failed',
    'carrier_payment_profile_accounting_link_missing',
    'carrier_payment_profile_audit_failed',
    'scripts/carriers-factoring-payment-profile-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier factoring and payment profile is documented in `docs/carriers-factoring-payment-profile.md`',
    'scripts/carriers-factoring-payment-profile-check.ps1',
    'CarrierPaymentProfilePolicy',
    'carrier_payment_profile_policies',
    'Track factoring company, remittance profile, payment method, payment terms, quick pay eligibility, payment hold state, and verification state',
    'Permission-gate payment and banking fields',
    'Link payment profile to accounting workflows',
    'Audit payment profile changes'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier payment source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier payment documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier payment route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier factoring and payment profile is documented[\s\S]*?This factoring and payment profile pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier payment route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier payment route inventory entry: $route" } }

Write-Output "Carriers factoring and payment profile contract passed; route_count=$($carrierRoutes.Count)"
