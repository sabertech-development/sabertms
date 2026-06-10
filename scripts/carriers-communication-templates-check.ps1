$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-communication-templates.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_communication_template_store',
    'carrier_communication_template_activation_approval',
    'carrier_communication_template_restricted_merge_fields',
    'carrier_communication_template_workflow_surface',
    'carrier_communication_template_audit'
)

$sourceTerms = @(
    'CarrierCommunicationTemplatePolicy',
    'CarrierCommunicationTemplate',
    'carrier_communication_template_policies',
    'carrier_communication_template_rows',
    'carrier_communication_template_activation_allowed',
    'template_key',
    'template_type',
    'channel',
    'subject_template',
    'body_template',
    'merge_fields',
    'restricted_merge_fields',
    'approval_state',
    'active',
    'approved_by',
    'approved_at',
    'audit_state',
    'stable_error',
    'audit_operation',
    'carrier_communication_templates_contract_stores_approves_redacts_and_audits'
) + $controls

$docTerms = @(
    'Carrier Communication Templates',
    'Store templates for onboarding packet requests, insurance requests, tracking updates, compliance corrections, rate requests, and load assignment messages',
    'Support approval before template activation',
    'Redact restricted merge fields by permission',
    'Audit template changes',
    'carrier_communication_template_update_failed',
    'carrier_communication_template_activation_approval_required',
    'carrier_communication_template_restricted_merge_field_forbidden',
    'carrier_communication_template_workflow_surface_missing',
    'carrier_communication_template_audit_failed',
    'scripts/carriers-communication-templates-check.ps1'
) + $controls

$routeTerms = @(
    'Carrier communication templates are documented in `docs/carriers-communication-templates.md`',
    'scripts/carriers-communication-templates-check.ps1',
    'CarrierCommunicationTemplatePolicy',
    'carrier_communication_template_policies',
    'Store templates for onboarding packet requests, insurance requests, tracking updates, compliance corrections, rate requests, and load assignment messages',
    'Support approval before template activation',
    'Redact restricted merge fields by permission',
    'Audit template changes'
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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier communication template source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier communication template documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier communication template route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier communication templates are documented[\s\S]*?This communication templates pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier communication template route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier communication template route inventory entry: $route" } }

Write-Output "Carriers communication templates contract passed; route_count=$($carrierRoutes.Count)"
