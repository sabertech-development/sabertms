$ErrorActionPreference = 'Stop'

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$sourcePath = Join-Path $root 'frontend/src/pages/carriers.rs'
$docPath = Join-Path $root 'docs/carriers-training-support-notes.md'
$routesPath = Join-Path $root 'apiroutes.md'

foreach ($path in @($sourcePath, $docPath, $routesPath)) {
    if (-not (Test-Path -LiteralPath $path)) { throw "Missing required file: $path" }
}

$source = Get-Content -LiteralPath $sourcePath -Raw
$doc = Get-Content -LiteralPath $docPath -Raw
$routes = Get-Content -LiteralPath $routesPath -Raw

$controls = @(
    'carrier_training_support_operator_workflows',
    'carrier_training_support_failure_states',
    'carrier_training_support_escalation_path',
    'carrier_training_support_terse_notes',
    'carrier_training_support_rollout_review',
    'carrier_training_support_route_impact'
)

$workflows = @(
    'directory',
    'filters',
    'inspector',
    'contacts',
    'compliance',
    'insurance',
    'documents',
    'lanes',
    'onboarding',
    'performance',
    'import',
    'export'
)

$sourceTerms = @(
    'CarrierTrainingSupportPolicy',
    'CarrierTrainingSupportNote',
    'carrier_training_support_policies',
    'carrier_training_support_notes',
    'carrier_training_support_rows',
    'carrier_training_support_note_blocks_release',
    'carrier_training_support_contract_covers_operator_workflows_failures_escalation_and_rollout_review',
    'note_key',
    'workflow',
    'operator_note',
    'common_failure_states',
    'support_escalation_path',
    'review_before_rollout',
    'production_blocker',
    'route_impact',
    'carrier_training_support_workflow_missing',
    'carrier_training_support_failure_states_missing',
    'carrier_training_support_escalation_missing',
    'carrier_training_support_notes_too_verbose',
    'carrier_training_support_rollout_review_missing',
    'carrier_training_support_route_impact_missing'
) + $controls + $workflows

$docTerms = @(
    'Carrier Training And Support Notes',
    'Document how operators use directory, filters, inspector, contacts, compliance, insurance, documents, lanes, onboarding, performance, import, and export',
    'Include common failure states and support escalation path',
    'Keep notes terse and production-focused',
    'Review notes before rollout',
    'carrier_training_support_workflow_missing',
    'carrier_training_support_failure_states_missing',
    'carrier_training_support_escalation_missing',
    'carrier_training_support_notes_too_verbose',
    'carrier_training_support_rollout_review_missing',
    'carrier_training_support_route_impact_missing',
    'scripts/carriers-training-support-check.ps1'
) + $controls + $workflows

$routeTerms = @(
    'Carrier training and support notes are documented in `docs/carriers-training-support-notes.md`',
    'scripts/carriers-training-support-check.ps1',
    'CarrierTrainingSupportPolicy',
    'carrier_training_support_policies',
    'Document how operators use directory, filters, inspector, contacts, compliance, insurance, documents, lanes, onboarding, performance, import, and export',
    'Include common failure states and support escalation path',
    'Keep notes terse and production-focused',
    'Review notes before rollout'
) + $controls + $workflows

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

foreach ($term in $sourceTerms) { if (-not $source.Contains($term)) { throw "Missing carrier training/support source term: $term" } }
foreach ($term in $docTerms) { if (-not $doc.Contains($term)) { throw "Missing carrier training/support documentation term: $term" } }
foreach ($term in $routeTerms) { if (-not $routes.Contains($term)) { throw "Missing carrier training/support route documentation term: $term" } }

$routeSection = [regex]::Match($routes, 'Carrier training and support notes are documented[\s\S]*?This training and support notes pass adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.').Value
if ([string]::IsNullOrWhiteSpace($routeSection)) { throw 'Missing carrier training/support route documentation section.' }
foreach ($route in $carrierRoutes) { if (-not $routeSection.Contains($route)) { throw "Missing carrier training/support route inventory entry: $route" } }

Write-Output "Carriers training/support contract passed; route_count=$($carrierRoutes.Count)"
