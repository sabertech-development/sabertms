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

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $ApiFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing provider/version/privacy evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$ApiCorpus = ($ApiFiles | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }) -join "`n"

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
    'Batch 11 Provider Boundaries, API Versioning, Privacy, And Support Diagnostics Evidence',
    'batch_11_status: evidence_complete_with_owner_signoff_pending',
    'api_versioning_status: evidence_complete_with_owner_signoff_pending',
    'compatibility_status: evidence_complete_with_owner_signoff_pending',
    'privacy_policy_status: evidence_complete_with_owner_signoff_pending',
    'provider_boundary_status: evidence_complete_with_owner_signoff_pending',
    'support_diagnostics_status: evidence_complete_with_owner_signoff_pending',
    'API versioning and compatibility matrix',
    'Provider boundary matrix',
    'Privacy and diagnostics matrix',
    'Provider failure and support-safe behavior',
    'Additive-only response rules',
    'Deprecated field handling',
    'compatibility aliases',
    'Privacy policy applies to UI, APIs, logs, audit, exports, imports, notifications, diagnostics, screenshots, browser smoke artifacts, and test artifacts',
    'Support diagnostics remain collapsed',
    'provider unavailable',
    'credential unavailable',
    'geocode failure',
    'telematics failure',
    'webhook replay failure',
    'API subscription failure',
    'diagnostics unavailable'
)

$RouteTerms = @(
    'Network Batch 11 provider boundaries',
    'POST /api/locations/:id/geocode',
    'POST /api/locations/:id/timezone',
    'GET /api/locations/:id/geofence',
    'PUT /api/locations/:id/geofence',
    'GET /api/assets/:id/tracking-provider',
    'PUT /api/assets/:id/tracking-provider',
    'GET /api/assets/:id/telematics',
    'POST /api/assets/telematics/webhooks/:provider',
    'customer API subscription',
    'provider unavailable',
    'support diagnostics remain collapsed'
)

$ApiTerms = @(
    'default_contract_version',
    'contract_version',
    'stable errors',
    'redaction',
    'geocode',
    'telematics',
    'webhooks',
    'tracking-provider',
    'api_subscription',
    'provider',
    'diagnostics'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms $EvidenceTerms
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($RouteTerms + $EvidenceTerms)
Require-Terms -Name 'api source corpus' -Content $ApiCorpus -Terms $ApiTerms

if ($NetworkPlan.Contains('### Network Batch 11 - Provider Boundaries, API Versioning, Privacy, And Support Diagnostics')) {
    $Missing += 'network.md: Batch 11 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network provider/version/privacy evidence contract passed; batch=11; owner_signoff=pending'
