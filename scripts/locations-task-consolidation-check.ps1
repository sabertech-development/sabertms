$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot
$SourcePath = Join-Path $RepoRoot 'backend/src/api/locations.rs'
$DocPath = Join-Path $RepoRoot 'docs/locations-task-consolidation.md'
$RoutesPath = Join-Path $RepoRoot 'apiroutes.md'

$Source = Get-Content -Raw -Path $SourcePath
$Doc = Get-Content -Raw -Path $DocPath
$Routes = Get-Content -Raw -Path $RoutesPath

$Controls = @(
    'location_task_consolidation_overlap_review',
    'location_task_consolidation_merge_plan',
    'location_task_consolidation_acceptance_preservation',
    'location_task_consolidation_requirement_preservation',
    'location_task_consolidation_renumbering',
    'location_task_consolidation_route_impact'
)

$Terms = @(
    'LocationTaskConsolidationPolicy',
    'LocationTaskConsolidationRecord',
    'location_task_consolidation_policies',
    'location_task_consolidation_records',
    'location_task_consolidation_rows',
    'location_task_consolidation_record_has_required_controls',
    'location_task_consolidation_record_preserves_acceptance_criteria',
    'consolidation_key',
    'reviewed_scope',
    'overlap_decision',
    'preserved_acceptance_criteria',
    'preserved_requirements',
    'renumbering_result',
    'audit_evidence',
    'route_impact',
    'Review all Location tasks for duplicate or overlapping scope',
    'Merge repeated requirements without losing acceptance criteria',
    'Preserve route, permission, audit, testing, geocode, geofence, data quality, and production-readiness requirements',
    'Renumber the task list after consolidation',
    'location_task_consolidation_overlap_review_missing',
    'location_task_consolidation_merge_plan_missing',
    'location_task_consolidation_acceptance_lost',
    'location_task_consolidation_requirement_lost',
    'location_task_consolidation_renumbering_missing',
    'location_task_consolidation_route_impact_missing',
    'docs/locations-task-consolidation.md',
    'scripts/locations-task-consolidation-check.ps1',
    'Locations task consolidation contract passed.'
)

$LocationRoutes = @(
    'GET /api/locations?q={query}&limit={limit}', 'POST /api/locations', 'GET /api/locations/export',
    'POST /api/locations/import', 'POST /api/locations/import/validate', 'GET /api/locations/:id',
    'PATCH /api/locations/:id', 'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode', 'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags', 'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block', 'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore', 'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review', 'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive', 'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore', 'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks', 'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review', 'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers', 'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers', 'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history', 'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents', 'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions', 'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts', 'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id', 'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours', 'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar', 'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules', 'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules', 'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence', 'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

if ($LocationRoutes.Count -ne 51) { throw "Expected 51 Location routes, found $($LocationRoutes.Count)" }

foreach ($Control in $Controls) {
    foreach ($Content in @($Source, $Doc, $Routes)) {
        if (-not $Content.Contains($Control)) {
            throw "Missing Location task consolidation control: $Control"
        }
    }
}

foreach ($Term in $Terms) {
    foreach ($Content in @($Source, $Doc, $Routes)) {
        if (-not $Content.Contains($Term)) {
            throw "Missing Location task consolidation term: $Term"
        }
    }
}

foreach ($Route in $LocationRoutes) {
    foreach ($Content in @($Source, $Doc, $Routes)) {
        if (-not $Content.Contains($Route)) {
            throw "Missing Location task consolidation route: $Route"
        }
    }
}

$RouteSectionPattern = 'Location task consolidation is documented[\s\S]*?This task consolidation pass adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push\.'
if ($Routes -notmatch $RouteSectionPattern) {
    throw 'Missing Location task consolidation apiroutes.md section.'
}

Write-Output "Locations task consolidation contract passed; route_count=$($LocationRoutes.Count)"
