$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'
$CustomerSourcePath = Join-Path $Root 'backend/src/api/customers.rs'
$CustomerFrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'

$RequiredFiles = @(
    $EvidencePath,
    $RoutesPath,
    $NetworkPlanPath,
    $CustomerSourcePath,
    $CustomerFrontendPath,
    (Join-Path $Root 'docs/customers-route-documentation.md'),
    (Join-Path $Root 'docs/customers-acceptance-criteria.md'),
    (Join-Path $Root 'docs/customers-release-blockers.md'),
    (Join-Path $Root 'docs/customers-export-controls.md'),
    (Join-Path $Root 'docs/customers-data-retention-policy.md'),
    (Join-Path $Root 'docs/customers-purge-workflow.md'),
    (Join-Path $Root 'docs/customers-master-data-governance.md'),
    (Join-Path $Root 'docs/customers-privacy-classification.md'),
    (Join-Path $Root 'scripts/customers-route-documentation-check.ps1'),
    (Join-Path $Root 'scripts/customers-acceptance-criteria-check.ps1'),
    (Join-Path $Root 'scripts/customers-release-blockers-check.ps1')
)

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing Customers freeze evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$CustomerSource = Get-Content -Raw -LiteralPath $CustomerSourcePath
$CustomerFrontend = Get-Content -Raw -LiteralPath $CustomerFrontendPath
$CustomerDocs = @(
    'docs/customers-route-documentation.md',
    'docs/customers-acceptance-criteria.md',
    'docs/customers-release-blockers.md',
    'docs/customers-export-controls.md',
    'docs/customers-data-retention-policy.md',
    'docs/customers-purge-workflow.md',
    'docs/customers-master-data-governance.md',
    'docs/customers-privacy-classification.md'
) | ForEach-Object { Get-Content -Raw -LiteralPath (Join-Path $Root $_) }
$CustomerDocCorpus = $CustomerDocs -join "`n"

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

$RoutesToCheck = @(
    '/customers',
    '/customers/:customer_id',
    'GET /api/customers',
    'POST /api/customers',
    'GET /api/customers/:id',
    'PATCH /api/customers/:id',
    'GET /api/customers/:id/contacts',
    'POST /api/customers/:id/contacts',
    'PATCH /api/customers/:id/contacts/:contact_id',
    'GET /api/customers/:id/locations',
    'POST /api/customers/:id/locations',
    'PATCH /api/customers/:id/locations/:location_id',
    'GET /api/customers/:id/lane-preferences',
    'PUT /api/customers/:id/lane-preferences',
    'GET /api/customers/:id/carrier-preferences',
    'PUT /api/customers/:id/carrier-preferences',
    'GET /api/customers/:id/blocked-carriers',
    'PUT /api/customers/:id/blocked-carriers',
    'GET /api/customers/:id/commodity-profile',
    'PUT /api/customers/:id/commodity-profile',
    'GET /api/customers/:id/restricted-commodities',
    'PUT /api/customers/:id/restricted-commodities',
    'GET /api/customers/:id/portal-access',
    'PUT /api/customers/:id/portal-access',
    'POST /api/customers/import/validate',
    'POST /api/customers/import',
    'GET /api/customers/export',
    'GET /api/customers/duplicates',
    'POST /api/customers/duplicates/reviews',
    'GET /api/customers/merge/preview',
    'POST /api/customers/merge',
    'PATCH /api/customers/:id/archive',
    'PATCH /api/customers/:id/restore',
    'POST /api/customers/:id/purge/preview',
    'POST /api/customers/:id/purge'
)

$EvidenceTerms = @(
    'Batch 3 Customers Production Freeze Evidence',
    'batch_3_status: evidence_complete_with_owner_signoff_pending',
    'customer_owner_signoff_status: pending',
    'runtime_compile_status: not_run_by_instruction',
    'Customers lifecycle evidence',
    'Customers write surface evidence',
    'Customers redaction evidence',
    'Customers import/export evidence',
    'Customers observability and data-quality evidence',
    'Customers unresolved blockers',
    'CSRF `customers.v1`',
    'idempotency',
    'route-owned audit',
    'tenant-scoped lookups',
    'restricted notes',
    'support diagnostics'
)

$CustomerDocTerms = @(
    'Every implemented Customers browser route and API route must also appear in `apiroutes.md`',
    'GET /api/customers',
    'PATCH /api/customers/:id',
    'POST /api/customers/import/validate',
    'POST /api/customers/import',
    'GET /api/customers/export',
    'duplicate',
    'legal hold',
    'purge',
    'redaction',
    'owner signoff',
    'customer_permission_denied',
    'missing_company_scope',
    'authentication_required'
)

$CustomerSourceTerms = @(
    'pub fn customer_routes',
    '.route("/", get(list_customers).post(create_customer))',
    '.route("/duplicates"',
    '.route("/merge"',
    '.route("/import"',
    '.route("/import/validate"',
    '.route("/export"',
    '.route("/:id/purge/preview"',
    '.route("/:id/purge"',
    '.route("/:id/archive"',
    '.route("/:id/restore"',
    'customers.v1',
    'idempotency'
)

$CustomerFrontendTerms = @(
    '/api/customers',
    'Saved view',
    'filter',
    'inspector',
    'Import',
    'Export',
    'aria-label',
    'role="grid"',
    'customer_can_export'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($RoutesToCheck + $EvidenceTerms)
Require-Terms -Name 'customer docs' -Content $CustomerDocCorpus -Terms $CustomerDocTerms
Require-Terms -Name 'customer source' -Content $CustomerSource -Terms $CustomerSourceTerms
Require-Terms -Name 'customer frontend' -Content $CustomerFrontend -Terms $CustomerFrontendTerms

if ($NetworkPlan.Contains('### Network Batch 3 - Customers Production Freeze')) {
    $Missing += 'network.md: Batch 3 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network Customers freeze evidence contract passed; batch=3; owner_signoff=pending'
