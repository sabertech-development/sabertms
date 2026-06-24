$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'

$SourceFiles = @(
    'backend/src/api/customers.rs',
    'backend/src/api/shippers.rs',
    'backend/src/api/carriers.rs',
    'backend/src/api/locations.rs',
    'frontend/src/pages/contact_log.rs',
    'frontend/src/pages/messages.rs'
)

$DocFiles = @(
    'docs/customers-route-documentation.md',
    'docs/shippers-route-documentation.md',
    'docs/carriers-route-documentation.md',
    'docs/locations-route-documentation.md'
)

$RequiredFiles = @($EvidencePath, $RoutesPath, $NetworkPlanPath)
$RequiredFiles += $SourceFiles | ForEach-Object { Join-Path $Root $_ }
$RequiredFiles += $DocFiles | ForEach-Object { Join-Path $Root $_ }

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing contact ledger evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$SourceCorpus = ($SourceFiles | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }) -join "`n"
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
    'Batch 13 Contact Ledger, Communication History, And Portal Exposure Evidence',
    'batch_13_status: evidence_complete_with_owner_signoff_pending',
    'contact_ledger_status: module_scoped_routes_documented_with_owner_signoff_pending',
    'communication_history_status: evidence_complete_with_owner_signoff_pending',
    'consent_status: evidence_complete_with_owner_signoff_pending',
    'portal_exposure_status: evidence_complete_with_owner_signoff_pending',
    'notification_audit_status: evidence_complete_with_owner_signoff_pending',
    'Contact ownership matrix',
    'Communication, consent, and notification matrix',
    'Portal exposure matrix',
    '/network/contacts is not registered',
    '/contact-log',
    '/messages',
    'do-not-contact',
    'internal-only',
    'external-visible',
    'never-exposed',
    'raw email/SMS bodies',
    'strict redaction'
)

$RouteTerms = @(
    'Network Batch 13 contact ledger',
    'GET /api/customers/:id/contacts',
    'POST /api/customers/:id/contacts',
    'PATCH /api/customers/:id/contacts/:contact_id',
    'GET /api/shippers/:id/contacts',
    'POST /api/shippers/:id/contacts',
    'PATCH /api/shippers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/contacts',
    'POST /api/carriers/:id/contacts',
    'PATCH /api/carriers/:id/contacts/:contact_id',
    'GET /api/carriers/:id/communication-history',
    'GET /api/locations/:id/contacts',
    'POST /api/locations/:id/contacts',
    'PATCH /api/locations/:id/contacts/:contact_id',
    '/contact-log/:contact_id',
    '/messages/:message_id',
    'portal exposure'
)

$SourceTerms = @(
    'contacts',
    'communication',
    'portal',
    'notification',
    'do_not_contact',
    'email',
    'phone',
    'audit',
    'redaction'
)

$DocTerms = @(
    'contacts',
    'communication',
    'portal',
    'notification',
    'permission',
    'audit',
    'redaction',
    'CSRF',
    'idempotency'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($EvidenceTerms + $RouteTerms)
Require-Terms -Name 'source corpus' -Content $SourceCorpus -Terms $SourceTerms
Require-Terms -Name 'route docs corpus' -Content $DocCorpus -Terms $DocTerms

if ($NetworkPlan.Contains('### Network Batch 13 - Contact Ledger, Communication History, And Portal Exposure')) {
    $Missing += 'network.md: Batch 13 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network contact ledger evidence contract passed; batch=13; owner_signoff=pending'
