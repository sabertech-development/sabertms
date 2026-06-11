$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-purge-workflow.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $BackendPath)) {
    if (-not (Test-Path -LiteralPath $Path)) {
        $Missing += "missing required file: $Path"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredSteps = @(
    'admin_permission_gate',
    'retention_eligibility_check',
    'affected_records_preview',
    'legal_hold_block',
    'active_operational_reference_block',
    'purge_confirmation',
    'audit_decision'
)

$RequiredBackendTerms = @(
    'LocationPurgeWorkflowStep',
    'location_purge_workflow_steps',
    'step_key',
    'required_permission',
    'required_evidence',
    'blocked_when',
    'stable_error',
    'audit_operation',
    'location_purge_workflow_contract_requires_admin_preview_blockers_and_audit'
)

$RequiredDocTerms = @(
    'Locations Purge Workflow',
    'Require admin permission and retention eligibility',
    'Preview affected records before purge',
    'Block purge when legal hold or active operational references exist',
    'Audit purge decisions',
    'location_data_retention_policies',
    'location_purge_permission_denied',
    'location_purge_retention_not_eligible',
    'location_purge_preview_required',
    'location_purge_legal_hold_active',
    'location_purge_active_reference_exists',
    'location_purge_confirmation_required',
    'location_purge_audit_failed',
    'location_purge_decision',
    'scripts/locations-purge-workflow-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Location purge workflow is documented in `docs/locations-purge-workflow.md`',
    'scripts/locations-purge-workflow-check.ps1',
    'LocationPurgeWorkflowStep',
    'location_purge_workflow_steps',
    'Require admin permission and retention eligibility',
    'Preview affected records before purge',
    'Block purge when legal hold or active operational references exist',
    'Audit purge decisions',
    'location_data_retention_policies',
    'location_purge_permission_denied',
    'location_purge_retention_not_eligible',
    'location_purge_preview_required',
    'location_purge_legal_hold_active',
    'location_purge_active_reference_exists',
    'location_purge_confirmation_required',
    'location_purge_audit_failed',
    'location_purge_decision',
    'Locations purge workflow contract passed.'
)

$FullLocationRoutes = @(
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

foreach ($Step in $RequiredSteps) {
    if ($Docs.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "location purge docs step: $Step" }
    if ($RouteDocs.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location purge step: $Step" }
    if ($Backend.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location purge step: $Step" }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location purge backend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location purge docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes location purge term: $Fragment" }
}

foreach ($Route in $FullLocationRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location purge docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location purge route: $Route" }
}

foreach ($Fragment in @(
    'docs/locations-purge-workflow.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Require admin permission and retention eligibility',
    'Preview affected records before purge',
    'Block purge when legal hold or active operational references exist',
    'Audit purge decisions',
    'location_data_retention_policies',
    'location_purge_permission_denied',
    'location_purge_retention_not_eligible',
    'location_purge_preview_required',
    'location_purge_legal_hold_active',
    'location_purge_active_reference_exists',
    'location_purge_confirmation_required',
    'location_purge_audit_failed',
    'location_purge_decision',
    'Locations purge workflow contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location purge script term: $Fragment" }
}

if ($FullLocationRoutes.Count -ne 51) { $Missing += "location purge full route count: $($FullLocationRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations purge workflow contract passed.'
