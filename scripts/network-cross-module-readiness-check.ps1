$ErrorActionPreference = 'Stop'

$Root = Resolve-Path (Join-Path $PSScriptRoot '..')
$EvidencePath = Join-Path $Root 'docs/network-scope-freeze.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$NetworkPlanPath = Join-Path $Root 'network.md'
$AppPath = Join-Path $Root 'frontend/src/app.rs'
$LoadsFrontendPath = Join-Path $Root 'frontend/src/pages/loads.rs'
$LoadboardSourcePath = Join-Path $Root 'backend/src/api/loadboard.rs'

$RequiredFiles = @(
    $EvidencePath,
    $RoutesPath,
    $NetworkPlanPath,
    $AppPath,
    $LoadsFrontendPath,
    $LoadboardSourcePath
)

foreach ($Path in $RequiredFiles) {
    if (-not (Test-Path -LiteralPath $Path)) {
        throw "Missing cross-module readiness evidence input: $Path"
    }
}

$Evidence = Get-Content -Raw -LiteralPath $EvidencePath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$NetworkPlan = Get-Content -Raw -LiteralPath $NetworkPlanPath
$AppSource = Get-Content -Raw -LiteralPath $AppPath
$LoadsFrontend = Get-Content -Raw -LiteralPath $LoadsFrontendPath
$LoadboardSource = Get-Content -Raw -LiteralPath $LoadboardSourcePath
$LoadSources = "$LoadsFrontend`n$LoadboardSource"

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

$BrowserRoutes = @(
    '/customers',
    '/customers/:customer_id',
    '/shippers',
    '/carriers',
    '/carriers/:carrier_id',
    '/assets',
    '/assets/:asset_id/assignments',
    '/locations',
    '/locations/:location_id',
    '/loads',
    '/loads/new',
    '/tasks',
    '/documents',
    '/compliance',
    '/accounting',
    '/carrier-payments',
    '/ifta',
    '/fuel',
    '/search',
    '/messages',
    '/contact-log'
)

$RelationshipRoutes = @(
    'GET /api/customers/:id',
    'GET /api/customers/:id/locations',
    'GET /api/customers/:id/carrier-preferences',
    'GET /api/customers/:id/blocked-carriers',
    'GET /api/shippers/:id',
    'GET /api/shippers/:id/locations',
    'GET /api/shippers/:id/load-defaults',
    'GET /api/carriers/:id',
    'GET /api/carriers/:id/compliance',
    'GET /api/carriers/:id/lanes',
    'GET /api/assets',
    'GET /api/assets/:id',
    'GET /api/assets/:id/assignments',
    'POST /api/assets/:id/assignments',
    'PATCH /api/assets/:id/assignments/:assignment_id',
    'GET /api/assets/:id/load-history',
    'GET /api/locations/:id',
    'GET /api/locations/:id/customers',
    'GET /api/locations/:id/load-history',
    'GET /api/locations/:id/open-loads',
    'GET /api/locations/:id/calendar',
    'GET /api/locations/:id/appointment-rules',
    'GET /api/locations/:id/access-rules',
    'GET /api/tasks',
    'GET /api/documents',
    'GET /api/admin/compliance',
    'GET /api/finance/accounting',
    'GET /api/finance/carrier-payments',
    'GET /api/finance/ifta',
    'GET /api/finance/fuel',
    'GET /api/search',
    'GET /api/messages',
    'GET /api/contact-log'
)

$NewLoadRoutes = @(
    'POST /api/loadboard/loads',
    'GET /api/loadboard/loads/requirements',
    'GET /api/loadboard/loads/templates',
    'POST /api/loadboard/loads/templates/:template_id/create-load',
    'GET /api/loadboard/loads/tenders',
    'POST /api/loadboard/loads/tenders/:tender_id/accept',
    'POST /api/loadboard/loads/import/validate',
    'GET /api/loadboard/loads/:id/documents',
    'POST /api/loadboard/loads/:id/documents'
)

$EvidenceTerms = @(
    'Batch 8 Cross-Module Relationships And New Load Readiness Evidence',
    'batch_8_status: evidence_complete_with_owner_signoff_pending',
    'cross_module_relationship_status: evidence_complete_with_owner_signoff_pending',
    'cross_module_owner_signoff_status: pending',
    'runtime_compile_status: not_run_by_instruction',
    'relationship_runtime_status: source_and_route_documented_only',
    'Cross-module dependency map',
    'New Load readiness matrix',
    'Relationship blocker evidence',
    'Cross-module redaction and audit evidence',
    'strictest redaction policy wins',
    'duplicate active asset/load assignment',
    'unsupported reverse mutation',
    'cross-company identifier',
    'orphan relationship',
    'stable redacted errors',
    'route-owned audit',
    'selected_rate_snapshot'
)

$SourceTerms = @(
    'NEW_LOAD_FINAL_CREATE_CONTRACT',
    'NEW_LOAD_REQUIREMENTS_CONTRACT',
    'NEW_LOAD_TEMPLATE_LIST_CONTRACT',
    'NEW_LOAD_TENDER_LIST_CONTRACT',
    'NEW_LOAD_IDEMPOTENCY_HEADER',
    'new_load_create_submission_plan',
    'new_load_permission_policy',
    'pickup_at_required',
    'delivery_before_pickup',
    'create_load_duplicate_detection_is_company_scoped_and_documented'
)

Require-Terms -Name 'evidence' -Content $Evidence -Terms ($BrowserRoutes + $RelationshipRoutes + $NewLoadRoutes + $EvidenceTerms)
Require-Terms -Name 'apiroutes' -Content $Routes -Terms ($BrowserRoutes + $RelationshipRoutes + $NewLoadRoutes + $EvidenceTerms)
Require-Terms -Name 'frontend app routes' -Content $AppSource -Terms $BrowserRoutes
Require-Terms -Name 'new load source' -Content $LoadSources -Terms ($NewLoadRoutes + $SourceTerms)

if ($NetworkPlan.Contains('### Network Batch 8 - Cross-Module Relationships And New Load Readiness')) {
    $Missing += 'network.md: Batch 8 was not removed after completion'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Network cross-module readiness evidence contract passed; batch=8; owner_signoff=pending'
