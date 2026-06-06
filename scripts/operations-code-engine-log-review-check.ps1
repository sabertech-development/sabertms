$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$RunbookPath = Join-Path $Root 'docs/operations-code-engine-log-review.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$EvidencePath = Join-Path $Root 'docs/operations-production-evidence-index.md'

$Runbook = Get-Content -Raw -LiteralPath $RunbookPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Evidence = Get-Content -Raw -LiteralPath $EvidencePath

$RequiredRunbookTerms = @(
    'Operations Code Engine Log Review',
    'after post-deploy Operations smoke',
    'ibmcloud ce application get --name',
    'ibmcloud ce revision logs --revision',
    'ibmcloud ce application logs --name',
    'WASM panics',
    'backend panics',
    'repeated 500s',
    'auth loops',
    'migration errors',
    'export failures',
    'route permission failures',
    'expected 401 or 403',
    'client-side loops',
    'sanitized log evidence',
    'release blocked',
    'credentials, cookies, tokens, database URLs, or restricted payloads',
    'private notes',
    'margin',
    'cost',
    'correlation id',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    'GET /api/operations/audit',
    'GET /api/operations/activity',
    'POST /api/operations/exports'
)

$RequiredRouteDocs = @(
    'docs/operations-code-engine-log-review.md',
    'scripts/operations-code-engine-log-review-check.ps1',
    'operations_code_engine_log_review_has_release_signoff_gate',
    'live Code Engine log review',
    'GET /api/operations/command-center',
    'GET /api/operations/observability',
    'GET /api/operations/audit',
    'GET /api/operations/activity',
    'POST /api/operations/exports'
)

$RequiredEvidenceTerms = @(
    'live Code Engine log review',
    'docs/operations-code-engine-log-review.md',
    'scripts/operations-code-engine-log-review-check.ps1',
    'blocker when unresolved panics, repeated 500s, auth loops, migration errors, export failures, or unsafe permission loops appear'
)

$ForbiddenRunbookTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'cookie:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredRunbookTerms) {
    if ($Runbook.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "log review runbook: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocs) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredEvidenceTerms) {
    if ($Evidence.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "evidence index: $Fragment"
    }
}

foreach ($Fragment in $ForbiddenRunbookTerms) {
    if ($Runbook.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden log review runbook term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Operations Code Engine log review check passed.'
