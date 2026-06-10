$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-remittance-banking-verification.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_remittance_banking_verification_store',
    'carrier_remittance_banking_verification_approval_gate',
    'carrier_remittance_banking_verification_blockers',
    'carrier_remittance_banking_verification_permission_gate',
    'carrier_remittance_banking_verification_audit'
)

$sourceTerms = @(
    'CarrierRemittanceBankingVerificationPolicy',
    'CarrierRemittanceBankingVerification',
    'carrier_remittance_banking_verification_policies',
    'carrier_remittance_banking_verification_rows',
    'carrier_remittance_banking_activation_allowed',
    'remittance_address_verified',
    'bank_account_reference_verified',
    'factoring_assignment_verified',
    'payment_contact_verified',
    'approval_state',
    'activation_state',
    'verification_blockers',
    'verification_evidence',
    'stable_error',
    'audit_operation',
    'carrier_remittance_banking_verification_contract_verifies_gates_blocks_and_audits'
) + $controls

$docTerms = @(
    'Carrier Remittance and Banking Verification',
    'Verify remittance address, bank account reference, factoring assignment, and payment contact',
    'Require approval before payment profile activation',
    'Surface verification blockers',
    'Audit verification actions',
    'carrier_remittance_banking_verification_update_failed',
    'carrier_remittance_banking_verification_approval_required',
    'carrier_remittance_banking_verification_blocked',
    'carrier_remittance_banking_verification_permission_denied',
    'carrier_remittance_banking_verification_audit_failed',
    'scripts/carriers-remittance-banking-verification-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier remittance and banking verification is documented in `docs/carriers-remittance-banking-verification.md`',
    'scripts/carriers-remittance-banking-verification-check.ps1',
    'CarrierRemittanceBankingVerificationPolicy',
    'carrier_remittance_banking_verification_policies',
    'Verify remittance address, bank account reference, factoring assignment, and payment contact',
    'Require approval before payment profile activation',
    'Surface verification blockers',
    'Audit verification actions'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier remittance banking source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier remittance banking documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier remittance banking route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier remittance and banking verification is documented[\s\S]*?This remittance and banking verification pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier remittance banking route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier remittance banking route inventory entry: $route" } }

Write-Output "Carriers remittance and banking verification contract passed; route_count=$($carrierRoutes.Count)"
