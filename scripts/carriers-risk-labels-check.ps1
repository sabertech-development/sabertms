$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-risk-labels.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_risk_label_supported_categories',
    'carrier_risk_label_task_classification',
    'carrier_risk_label_high_risk_verification',
    'carrier_risk_label_release_blockers',
    'carrier_risk_label_acceptance',
    'carrier_risk_label_route_impact'
)

$sourceTerms = @(
    'CarrierRiskLabelPolicy',
    'CarrierRiskLabel',
    'carrier_risk_label_policies',
    'carrier_risk_label_rows',
    'carrier_risk_label_requires_extra_verification',
    'carrier_risk_labels_contract_maps_high_risk_release_blockers_and_acceptance',
    'risk_key',
    'risk_label',
    'risk_category',
    'severity',
    'task_scope',
    'route_scope',
    'extra_verification',
    'release_blocker_rule',
    'risk_acceptance',
    'route_impact',
    'stable_error',
    'audit_operation',
    'risk: security',
    'risk: migration',
    'risk: performance',
    'risk: external dependency',
    'risk: production deploy',
    'risk: compliance',
    'risk: financial',
    'risk: fraud',
    'risk: payment',
    'risk: data quality'
) + $controls

$docTerms = @(
    'Carrier Risk Labels',
    'Label tasks with security, migration, performance, external dependency, production deploy, compliance, financial, fraud, payment, and data quality risk',
    'Require extra verification for high-risk labels',
    'Use labels in release blockers',
    'Document risk acceptance',
    'carrier_risk_label_missing',
    'carrier_risk_label_high_risk_verification_missing',
    'carrier_risk_label_release_blocker_missing',
    'carrier_risk_label_acceptance_missing',
    'carrier_risk_label_route_impact_missing',
    'scripts/carriers-risk-labels-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier risk labels are documented in `docs/carriers-risk-labels.md`',
    'scripts/carriers-risk-labels-check.ps1',
    'CarrierRiskLabelPolicy',
    'carrier_risk_label_policies',
    'Label tasks with security, migration, performance, external dependency, production deploy, compliance, financial, fraud, payment, and data quality risk',
    'Require extra verification for high-risk labels',
    'Use labels in release blockers',
    'Document risk acceptance'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier risk labels source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier risk labels documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier risk labels route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier risk labels are documented[\s\S]*?This risk labels pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier risk labels route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier risk labels route inventory entry: $route" } }

Write-Output "Carriers risk labels contract passed; route_count=$($carrierRoutes.Count)"
