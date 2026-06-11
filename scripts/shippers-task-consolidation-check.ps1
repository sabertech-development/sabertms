$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$sourcePath = Join-Path $repoRoot 'frontend/src/pages/shippers.rs'
$docPath = Join-Path $repoRoot 'docs/shippers-task-consolidation.md'
$routesPath = Join-Path $repoRoot 'apiroutes.md'

$source = Get-Content -Raw -Path $sourcePath
$doc = Get-Content -Raw -Path $docPath
$routes = Get-Content -Raw -Path $routesPath

$controls = @(
    'shipper_task_consolidation_overlap_review',
    'shipper_task_consolidation_merge_plan',
    'shipper_task_consolidation_acceptance_preservation',
    'shipper_task_consolidation_requirement_preservation',
    'shipper_task_consolidation_renumbering',
    'shipper_task_consolidation_route_impact'
)

$terms = @(
    'ShipperTaskConsolidationPolicy',
    'ShipperTaskConsolidationRecord',
    'shipper_task_consolidation_policies',
    'shipper_task_consolidation_records',
    'shipper_task_consolidation_rows',
    'shipper_task_consolidation_record_has_required_controls',
    'shipper_task_consolidation_record_preserves_acceptance_criteria',
    'consolidation_key',
    'reviewed_scope',
    'overlap_decision',
    'preserved_acceptance_criteria',
    'preserved_requirements',
    'renumbering_result',
    'audit_evidence',
    'route_impact',
    'Review all Shipper tasks for duplicate or overlapping scope',
    'Merge repeated requirements without losing acceptance criteria',
    'Preserve route, permission, audit, testing, pickup rule, access rule, EDI/API mapping, data quality, and production-readiness requirements',
    'Renumber the task list after consolidation',
    'shipper_task_consolidation_overlap_review_missing',
    'shipper_task_consolidation_merge_plan_missing',
    'shipper_task_consolidation_acceptance_lost',
    'shipper_task_consolidation_requirement_lost',
    'shipper_task_consolidation_renumbering_missing',
    'shipper_task_consolidation_route_impact_missing',
    'docs/shippers-task-consolidation.md',
    'scripts/shippers-task-consolidation-check.ps1',
    'Shippers task consolidation contract passed.'
)

$shipperRoutes = @(
    'GET /api/shippers',
    'POST /api/shippers',
    'GET /api/shippers/export',
    'POST /api/shippers/import',
    'POST /api/shippers/import/validate',
    'GET /api/shippers/:id',
    'PATCH /api/shippers/:id',
    'GET /api/shippers/:id/locations',
    'POST /api/shippers/:id/locations',
    'PATCH /api/shippers/:id/locations/:location_id',
    'GET /api/shippers/:id/geofences',
    'PUT /api/shippers/:id/geofences',
    'GET /api/shippers/:id/check-ins',
    'POST /api/shippers/:id/check-ins',
    'PATCH /api/shippers/:id/check-ins/:check_in_id',
    'GET /api/shippers/:id/load-history',
    'GET /api/shippers/:id/open-loads',
    'GET /api/shippers/:id/performance',
    'GET /api/shippers/:id/detention-analytics',
    'GET /api/shippers/:id/missed-pickups',
    'GET /api/shippers/:id/risk-flags',
    'GET /api/shippers/:id/data-quality',
    'GET /api/shippers/:id/block',
    'POST /api/shippers/:id/block',
    'POST /api/shippers/:id/block/restore',
    'GET /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review',
    'POST /api/shippers/:id/needs-review/complete',
    'GET /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive',
    'POST /api/shippers/:id/archive/restore',
    'GET /api/shippers/:id/duplicate-candidates',
    'POST /api/shippers/:id/duplicate-review',
    'POST /api/shippers/:id/merge',
    'GET /api/shippers/:id/tasks',
    'POST /api/shippers/:id/tasks',
    'GET /api/shippers/:id/pickup-rules',
    'PUT /api/shippers/:id/pickup-rules',
    'GET /api/shippers/:id/appointment-rules',
    'PUT /api/shippers/:id/appointment-rules',
    'GET /api/shippers/:id/access-rules',
    'PUT /api/shippers/:id/access-rules',
    'GET /api/shippers/:id/restricted-instructions',
    'PUT /api/shippers/:id/restricted-instructions',
    'GET /api/shippers/:id/commodity-rules',
    'PUT /api/shippers/:id/commodity-rules',
    'GET /api/shippers/:id/packaging-rules',
    'PUT /api/shippers/:id/packaging-rules',
    'GET /api/shippers/:id/document-requirements',
    'PUT /api/shippers/:id/document-requirements',
    'GET /api/shippers/:id/documents',
    'PUT /api/shippers/:id/documents',
    'GET /api/shippers/:id/load-defaults',
    'PUT /api/shippers/:id/load-defaults',
    'GET /api/shippers/:id/required-reference-rules',
    'PUT /api/shippers/:id/required-reference-rules',
    'GET /api/shippers/:id/contacts',
    'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id'
)

foreach ($control in $controls) {
    foreach ($content in @($source, $doc, $routes)) {
        if (-not $content.Contains($control)) {
            throw "Missing Shipper task consolidation control: $control"
        }
    }
}

foreach ($term in $terms) {
    foreach ($content in @($source, $doc, $routes)) {
        if (-not $content.Contains($term)) {
            throw "Missing Shipper task consolidation term: $term"
        }
    }
}

foreach ($route in $shipperRoutes) {
    foreach ($content in @($source, $doc, $routes)) {
        if (-not $content.Contains($route)) {
            throw "Missing Shipper task consolidation route: $route"
        }
    }
}

$routeSectionPattern = 'Shipper task consolidation is documented[\s\S]*?This task consolidation pass adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push\.'
if ($routes -notmatch $routeSectionPattern) {
    throw 'Missing Shipper task consolidation apiroutes.md section.'
}

Write-Output 'Shippers task consolidation contract passed.'
Write-Output "route_count=$($shipperRoutes.Count)"
