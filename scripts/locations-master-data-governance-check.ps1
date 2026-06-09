$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/locations-master-data-governance.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/locations.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredDomains = @(
    'identity_profile',
    'address_geocode_profile',
    'lifecycle_status',
    'contact_directory',
    'operating_hours_calendar',
    'appointment_rules',
    'access_rules',
    'geofence_profile',
    'linked_customers',
    'linked_carriers',
    'document_profile',
    'restricted_instructions',
    'import_export_governance',
    'data_quality_governance'
)

$RequiredTerms = @(
    'source of truth',
    'data steward',
    'accountable owner',
    'governed field',
    'approval required',
    'governed field changes',
    'location_master_data_governance_unauthorized_change',
    'location_master_data_governance_missing_approval',
    'location_master_data_governance_source_of_truth_conflict',
    'location_master_data_governance_steward_required',
    'location_master_data_governance_decision',
    'location_master_data_governance_update'
)

$RequiredRouteDocTerms = @(
    'Location master data governance is documented in `docs/locations-master-data-governance.md`',
    'scripts/locations-master-data-governance-check.ps1',
    'location_master_data_governance_rules',
    'source of truth, data steward, accountable owner, governed fields, approval requirement, stable errors, and audit operation',
    'Require approval for governed field changes',
    'Audit governance decisions'
)

$RequiredBackendTerms = @(
    'LocationMasterDataGovernanceRule',
    'location_master_data_governance_rules',
    'data_domain',
    'source_of_truth',
    'data_steward',
    'accountable_owner',
    'governed_fields',
    'approval_route',
    'approval_required_for',
    'stable_error',
    'audit_operation',
    'location_master_data_governance_contract_defines_ownership_approval_and_audit'
)

$RequiredRoutes = @(
    '/locations',
    '/locations/:location_id',
    '/locations?selected_id={location_id}',
    'GET /api/locations?q={query}&limit={limit}',
    'POST /api/locations',
    'GET /api/locations/export',
    'POST /api/locations/import',
    'POST /api/locations/import/validate',
    'GET /api/locations/:id',
    'PATCH /api/locations/:id',
    'PATCH /api/locations/:id/address-correction',
    'POST /api/locations/:id/geocode',
    'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/risk-flags',
    'GET /api/locations/:id/data-quality',
    'GET /api/locations/:id/block',
    'POST /api/locations/:id/block',
    'POST /api/locations/:id/block/restore',
    'GET /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review',
    'POST /api/locations/:id/needs-review/complete',
    'GET /api/locations/:id/archive',
    'POST /api/locations/:id/archive',
    'POST /api/locations/:id/archive/restore',
    'GET /api/locations/:id/tasks',
    'POST /api/locations/:id/tasks',
    'GET /api/locations/:id/duplicate-candidates',
    'POST /api/locations/:id/duplicate-review',
    'POST /api/locations/:id/merge',
    'GET /api/locations/:id/customers',
    'PUT /api/locations/:id/customers',
    'GET /api/locations/:id/carriers',
    'PUT /api/locations/:id/carriers',
    'GET /api/locations/:id/load-history',
    'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/documents',
    'PUT /api/locations/:id/documents',
    'GET /api/locations/:id/instructions',
    'PUT /api/locations/:id/instructions',
    'GET /api/locations/:id/contacts',
    'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id',
    'GET /api/locations/:id/hours',
    'PUT /api/locations/:id/hours',
    'GET /api/locations/:id/calendar',
    'PUT /api/locations/:id/calendar',
    'GET /api/locations/:id/appointment-rules',
    'PUT /api/locations/:id/appointment-rules',
    'GET /api/locations/:id/access-rules',
    'PUT /api/locations/:id/access-rules',
    'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence',
    'GET /api/locations/:id/restricted-instructions',
    'PUT /api/locations/:id/restricted-instructions'
)

$RequiredScriptTerms = @(
    'docs/locations-master-data-governance.md',
    'apiroutes.md',
    'backend/src/api/locations.rs',
    'Locations master data governance contract passed.'
)

$Missing = @()
foreach ($Domain in $RequiredDomains) {
    if ($Docs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "location master data governance docs domain: $Domain" }
    if ($RouteDocs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location master data governance domain: $Domain" }
    if ($Backend.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "backend location master data governance domain: $Domain" }
}
foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location master data governance docs term: $Fragment" }
}
foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "location master data governance docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes location master data governance route: $Route" }
}
foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes location master data governance term: $Fragment" }
}
foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "backend location master data governance term: $Fragment" }
}
foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "location master data governance script term: $Fragment" }
}
if ($RequiredRoutes.Count -ne 54) { $Missing += "location master data governance route count: $($RequiredRoutes.Count)" }

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Locations master data governance contract passed.'
