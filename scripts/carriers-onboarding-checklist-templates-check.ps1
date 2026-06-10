$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-onboarding-checklist-templates.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_onboarding_checklist_template_store',
    'carrier_onboarding_checklist_template_assignment',
    'carrier_onboarding_checklist_template_task_application',
    'carrier_onboarding_checklist_template_completion_owner',
    'carrier_onboarding_checklist_template_audit'
)

$sourceTerms = @(
    'CarrierOnboardingChecklistTemplatePolicy',
    'CarrierOnboardingChecklistTemplate',
    'carrier_onboarding_checklist_template_policies',
    'carrier_onboarding_checklist_template_rows',
    'carrier_onboarding_checklist_template_applies',
    'template_key',
    'carrier_type',
    'equipment_type',
    'compliance_profile',
    'risk_level',
    'template_tasks',
    'completion_owner',
    'completion_state',
    'applied_at',
    'audit_state',
    'stable_error',
    'audit_operation',
    'carrier_onboarding_checklist_templates_contract_assigns_applies_tracks_and_audits'
) + $controls

$docTerms = @(
    'Carrier Onboarding Checklist Templates',
    'Create checklist templates by carrier type, equipment type, compliance profile, and risk level',
    'Apply template tasks during carrier onboarding',
    'Track checklist completion and owner',
    'Audit checklist template changes',
    'carrier_onboarding_checklist_template_update_failed',
    'carrier_onboarding_checklist_template_assignment_missing',
    'carrier_onboarding_checklist_template_task_application_failed',
    'carrier_onboarding_checklist_template_completion_owner_required',
    'carrier_onboarding_checklist_template_audit_failed',
    'scripts/carriers-onboarding-checklist-templates-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier onboarding checklist templates are documented in `docs/carriers-onboarding-checklist-templates.md`',
    'scripts/carriers-onboarding-checklist-templates-check.ps1',
    'CarrierOnboardingChecklistTemplatePolicy',
    'carrier_onboarding_checklist_template_policies',
    'Create checklist templates by carrier type, equipment type, compliance profile, and risk level',
    'Apply template tasks during carrier onboarding',
    'Track checklist completion and owner',
    'Audit checklist template changes'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier onboarding checklist template source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier onboarding checklist template documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier onboarding checklist template route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier onboarding checklist templates are documented[\s\S]*?This onboarding checklist templates pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier onboarding checklist template route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier onboarding checklist template route inventory entry: $route" } }

Write-Output "Carriers onboarding checklist templates contract passed; route_count=$($carrierRoutes.Count)"
