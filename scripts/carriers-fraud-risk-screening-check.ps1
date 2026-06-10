$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-fraud-risk-screening.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_fraud_risk_screening_store',
    'carrier_fraud_risk_screening_assignment_block',
    'carrier_fraud_risk_screening_permission_gate',
    'carrier_fraud_risk_screening_override',
    'carrier_fraud_risk_screening_audit'
)

$sourceTerms = @(
    'CarrierFraudRiskScreeningPolicy',
    'CarrierFraudRiskScreening',
    'carrier_fraud_risk_screening_policies',
    'carrier_fraud_risk_screening_rows',
    'carrier_fraud_risk_assignment_blocked',
    'fraud_screening_provider',
    'screening_status',
    'risk_score',
    'risk_reason',
    'reviewed_by',
    'reviewed_at',
    'resolution',
    'override_state',
    'audit_state',
    'stable_error',
    'audit_operation',
    'carrier_fraud_risk_screening_contract_tracks_blocks_gates_and_audits'
) + $controls

$docTerms = @(
    'Carrier Fraud and Risk Screening',
    'Track fraud screening provider, screening status, risk score, risk reason, reviewed by, reviewed at, and resolution',
    'Prevent assignment when fraud screening blocks carrier use',
    'Permission-gate sensitive risk details',
    'Audit screening and override actions',
    'carrier_fraud_risk_screening_update_failed',
    'carrier_fraud_risk_screening_assignment_blocked',
    'carrier_fraud_risk_screening_permission_denied',
    'carrier_fraud_risk_screening_override_required',
    'carrier_fraud_risk_screening_audit_failed',
    'scripts/carriers-fraud-risk-screening-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier fraud and risk screening is documented in `docs/carriers-fraud-risk-screening.md`',
    'scripts/carriers-fraud-risk-screening-check.ps1',
    'CarrierFraudRiskScreeningPolicy',
    'carrier_fraud_risk_screening_policies',
    'Track fraud screening provider, screening status, risk score, risk reason, reviewed by, reviewed at, and resolution',
    'Prevent assignment when fraud screening blocks carrier use',
    'Permission-gate sensitive risk details',
    'Audit screening and override actions'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier fraud risk source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier fraud risk documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier fraud risk route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier fraud and risk screening is documented[\s\S]*?This fraud and risk screening pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier fraud risk route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier fraud risk route inventory entry: $route" } }

Write-Output "Carriers fraud and risk screening contract passed; route_count=$($carrierRoutes.Count)"
