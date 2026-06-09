$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/shippers-purge-workflow.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$FrontendPath = Join-Path $Root 'frontend/src/pages/shippers.rs'

$Missing = @()
foreach ($Path in @($DocsPath, $RoutesPath, $FrontendPath)) {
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
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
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

$RequiredFrontendTerms = @(
    'ShipperPurgeWorkflowStep',
    'shipper_purge_workflow_steps',
    'step_key',
    'required_permission',
    'required_evidence',
    'blocked_when',
    'stable_error',
    'audit_operation',
    'shipper_purge_workflow_contract_requires_admin_preview_blockers_and_audit'
)

$RequiredDocTerms = @(
    'Shippers Purge Workflow',
    'Require admin permission and retention eligibility',
    'Preview affected records before purge',
    'Block purge when legal hold or active operational references exist',
    'Audit purge decisions',
    'shipper_data_retention_policies',
    'shipper_purge_permission_denied',
    'shipper_purge_retention_not_eligible',
    'shipper_purge_preview_required',
    'shipper_purge_legal_hold_active',
    'shipper_purge_active_reference_exists',
    'shipper_purge_confirmation_required',
    'shipper_purge_audit_failed',
    'shipper_purge_decision',
    'scripts/shippers-purge-workflow-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Shipper purge workflow is documented in `docs/shippers-purge-workflow.md`',
    'scripts/shippers-purge-workflow-check.ps1',
    'ShipperPurgeWorkflowStep',
    'shipper_purge_workflow_steps',
    'Require admin permission and retention eligibility',
    'Preview affected records before purge',
    'Block purge when legal hold or active operational references exist',
    'Audit purge decisions',
    'shipper_data_retention_policies',
    'shipper_purge_permission_denied',
    'shipper_purge_retention_not_eligible',
    'shipper_purge_preview_required',
    'shipper_purge_legal_hold_active',
    'shipper_purge_active_reference_exists',
    'shipper_purge_confirmation_required',
    'shipper_purge_audit_failed',
    'shipper_purge_decision'
)

$RequiredRoutes = @(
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

if ($RequiredRoutes.Count -ne 59) {
    $Missing += "script Shipper route inventory count expected 59 but found $($RequiredRoutes.Count)"
}

foreach ($Step in $RequiredSteps) {
    if ($Docs.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper purge docs step: $Step" }
    if ($RouteDocs.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes shipper purge step: $Step" }
    if ($Frontend.IndexOf($Step, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend shipper purge step: $Step" }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper purge frontend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper purge docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes shipper purge term: $Fragment" }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper purge docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes shipper purge route: $Route" }
}

foreach ($Fragment in @(
    'docs/shippers-purge-workflow.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Require admin permission and retention eligibility',
    'Preview affected records before purge',
    'Block purge when legal hold or active operational references exist',
    'Audit purge decisions',
    'shipper_data_retention_policies',
    'shipper_purge_permission_denied',
    'shipper_purge_retention_not_eligible',
    'shipper_purge_preview_required',
    'shipper_purge_legal_hold_active',
    'shipper_purge_active_reference_exists',
    'shipper_purge_confirmation_required',
    'shipper_purge_audit_failed',
    'shipper_purge_decision',
    'Shippers purge workflow contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shipper purge script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers purge workflow contract passed.'
