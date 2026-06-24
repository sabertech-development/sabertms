$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'

$ApiFiles = @(
    'backend/src/api/customers.rs',
    'backend/src/api/shippers.rs',
    'backend/src/api/carriers.rs',
    'backend/src/api/assets.rs',
    'backend/src/api/locations.rs'
)

$DocFiles = @(
    'docs/customers-route-documentation.md',
    'docs/shippers-route-documentation.md',
    'docs/carriers-route-documentation.md',
    'docs/assets-route-documentation.md',
    'docs/locations-route-documentation.md'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $ApiFiles | ForEach-Object { Join-Path $Root $_ }
$RequiredFiles += $DocFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing unified permission/redaction/audit evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$ApiCorpus = ($ApiFiles | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }) -join "`n"
$DocCorpus = ($DocFiles | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }) -join "`n"

$Missing = @()

function Require-Terms {
    param(
        [string]$Name,
        [string]$Content,
        [string[]]$Terms
    )

    foreach ($Term in $Terms) {
        if ($Content.IndexOf($Term, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
            $script:Missing += "${Name}: $Term"
        }
    }
}

$EvidenceTerms = @(
    'Batch 9 Unified Network Permissions, Redaction, And Audit Matrix',
    'batch_9_status: evidence_complete_with_owner_signoff_pending',
    'unified_permission_matrix_status: evidence_complete_with_owner_signoff_pending',
    'unified_redaction_matrix_status: evidence_complete_with_owner_signoff_pending',
    'unified_audit_matrix_status: evidence_complete_with_owner_signoff_pending',
    'stable_error_matrix_status: evidence_complete_with_owner_signoff_pending',
    'rate_limit_matrix_status: documented_for_enforcement_review',
    'Unified permission matrix',
    'Unified redaction matrix',
    'Stable error matrix',
    'Audit matrix',
    'support details remain collapsed',
    'authentication_required',
    'missing_company_scope',
    'csrf_failed',
    'idempotency_conflict',
    'stale_conflict',
    'validation_failed',
    'database_unavailable',
    'audit_failed',
    'import_failed',
    'export_failed',
    'geocode_provider_failed',
    'provider_unavailable',
    'rate_limit_exceeded',
    'actor, company, route, operation',
    'redaction state',
    'correlation id'
)

$RouteTerms = @(
    'Network Batch 9 unified Network permissions',
    'GET /api/customers',
    'POST /api/customers',
    'GET /api/shippers',
    'POST /api/shippers',
    'GET /api/carriers',
    'POST /api/carriers',
    'GET /api/assets',
    'POST /api/assets',
    'GET /api/locations',
    'POST /api/locations',
    'restricted/support/admin/merge/legal-hold/purge/provider route variants',
    'authentication_required',
    'missing_company_scope',
    'rate_limit_exceeded',
    'route-owned audit',
    'correlation id'
)

$ApiTerms = @(
    'CUSTOMER_CSRF_HEADER',
    'CUSTOMER_IDEMPOTENCY_HEADER',
    'CUSTOMER_READ_PERMISSION',
    'SHIPPER_CSRF_HEADER',
    'SHIPPER_IDEMPOTENCY_HEADER',
    'SHIPPER_PERMISSION_READ',
    'CARRIER_CSRF_HEADER',
    'CARRIER_IDEMPOTENCY_HEADER',
    'CARRIER_PERMISSION_READ',
    'ASSET_CSRF_HEADER',
    'ASSET_IDEMPOTENCY_HEADER',
    'LOCATION_CSRF_HEADER',
    'LOCATION_IDEMPOTENCY_HEADER',
    'missing_company_scope',
    'require_permission',
    'redact',
    'audit_failed',
    'idempotency'
)

$DocTerms = @(
    'permissions',
    'stable errors',
    'audit',
    'redaction',
    'CSRF',
    'idempotency',
    'missing_company_scope',
    'authentication_required'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms $EvidenceTerms
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($RouteTerms + $EvidenceTerms)
Require-Terms -Name 'api source corpus' -Content $ApiCorpus -Terms $ApiTerms
Require-Terms -Name 'route docs corpus' -Content $DocCorpus -Terms $DocTerms

if ($NetworkPlan.Contains('### Network Batch 9 - Unified Network Permissions, Redaction, And Audit Matrix')) {
    $Missing += 'network.md: Batch 9 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network unified permission/redaction/audit evidence contract passed; batch=9; owner_signoff=pending'
