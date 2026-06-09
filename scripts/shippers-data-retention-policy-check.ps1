$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/shippers-data-retention-policy.md'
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

$RequiredDomains = @(
    'profile',
    'contacts',
    'pickup_locations',
    'pickup_rules',
    'access_rules',
    'commodity_rules',
    'document_requirements',
    'load_defaults',
    'performance',
    'notes',
    'audit'
)

$RequiredFrontendTerms = @(
    'ShipperDataRetentionPolicy',
    'shipper_data_retention_policies',
    'data_domain',
    'retention_period',
    'retention_trigger',
    'legal_hold_override',
    'purge_eligibility',
    'data_owner',
    'stable_error',
    'shipper_data_retention_policy_contract_classifies_retention_holds_and_purge_eligibility'
)

$RequiredDocTerms = @(
    'Shippers Data Retention Policy',
    'Define retention periods for profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, notes, and audit',
    'Respect legal hold overrides',
    'Document purge eligibility',
    'Add tests for retention classification',
    'retention classification',
    'legal hold overrides',
    'purge eligibility',
    'shipper_data_retention_legal_hold_active',
    'shipper_data_retention_purge_blocked',
    'shipper_data_retention_policy_required',
    'scripts/shippers-data-retention-policy-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Shipper data retention policy is documented in `docs/shippers-data-retention-policy.md`',
    'scripts/shippers-data-retention-policy-check.ps1',
    'ShipperDataRetentionPolicy',
    'shipper_data_retention_policies',
    'profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, notes, and audit',
    'Define retention periods for profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, notes, and audit',
    'Respect legal hold overrides',
    'Document purge eligibility',
    'Add tests for retention classification',
    'shipper_data_retention_legal_hold_active',
    'shipper_data_retention_purge_blocked',
    'shipper_data_retention_policy_required'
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

foreach ($Domain in $RequiredDomains) {
    if ($Docs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper retention docs domain: $Domain" }
    if ($RouteDocs.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes shipper retention domain: $Domain" }
    if ($Frontend.IndexOf($Domain, [StringComparison]::Ordinal) -lt 0) { $Missing += "frontend shipper retention domain: $Domain" }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper retention frontend term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "shipper retention docs term: $Fragment" }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes shipper retention term: $Fragment" }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "shipper retention docs route: $Route" }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::Ordinal) -lt 0) { $Missing += "apiroutes shipper retention route: $Route" }
}

foreach ($Fragment in @(
    'docs/shippers-data-retention-policy.md',
    'apiroutes.md',
    'frontend/src/pages/shippers.rs',
    'Define retention periods for profile, contacts, pickup locations, pickup rules, access rules, commodity rules, document requirements, load defaults, performance, notes, and audit',
    'Respect legal hold overrides',
    'Document purge eligibility',
    'Add tests for retention classification',
    'shipper_data_retention_legal_hold_active',
    'shipper_data_retention_purge_blocked',
    'shipper_data_retention_policy_required',
    'Shippers data retention policy contract passed.'
)) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "shipper retention script term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Shippers data retention policy contract passed.'
