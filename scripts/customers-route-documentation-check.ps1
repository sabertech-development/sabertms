$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredRoutes = @(
    '/customers',
    '/customers?selected_id={customer_id}',
    '/customers?status=archived',
    'GET /api/customers',
    'GET /api/customers/:id',
    'POST /api/customers',
    'PATCH /api/customers/:id',
    'GET /api/customers/:id/contacts',
    'POST /api/customers/:id/contacts',
    'PATCH /api/customers/:id/contacts/:contact_id',
    'GET /api/customers/:id/locations',
    'POST /api/customers/:id/locations',
    'PATCH /api/customers/:id/locations/:location_id',
    'GET /api/customers/:id/billing-rules',
    'PUT /api/customers/:id/billing-rules',
    'GET /api/customers/:id/load-defaults',
    'PUT /api/customers/:id/load-defaults',
    'GET /api/customers/:id/sla-calendars',
    'PUT /api/customers/:id/sla-calendars',
    'GET /api/customers/:id/portal-access',
    'PUT /api/customers/:id/portal-access',
    'GET /api/customers/:id/communication-preferences',
    'PUT /api/customers/:id/communication-preferences',
    'GET /api/customers/:id/compliance-records',
    'PUT /api/customers/:id/compliance-records',
    'GET /api/customers/:id/scorecard',
    'PUT /api/customers/:id/scorecard',
    'GET /api/customers/:id/claims',
    'PUT /api/customers/:id/claims',
    'GET /api/customers/:id/invoice-disputes',
    'PUT /api/customers/:id/invoice-disputes',
    'GET /api/customers/:id/service-failures',
    'PUT /api/customers/:id/service-failures',
    'GET /api/customers/:id/automation-rules',
    'POST /api/customers/:id/automation-rules/dry-run',
    'PUT /api/customers/:id/automation-rules',
    'GET /api/customers/:id/approval-workflows',
    'POST /api/customers/:id/approval-workflows',
    'PATCH /api/customers/:id/approval-workflows/:approval_id',
    'GET /api/customers/:id/external-identifiers',
    'PUT /api/customers/:id/external-identifiers',
    'GET /api/customers/:id/privacy-classification',
    'GET /api/customers/:id/documents/requirements',
    'PUT /api/customers/:id/documents/requirements',
    'GET /api/customers/:id/service-rules',
    'PUT /api/customers/:id/service-rules',
    'GET /api/customers/:id/tender-rules',
    'PUT /api/customers/:id/tender-rules',
    'GET /api/customers/:id/edi-api-profile',
    'PUT /api/customers/:id/edi-api-profile',
    'GET /api/customers/:id/contracts',
    'GET /api/customers/:id/rate-agreements',
    'PUT /api/customers/:id/rate-agreements',
    'GET /api/customers/:id/activity',
    'PATCH /api/customers/:id/archive',
    'PATCH /api/customers/:id/restore',
    'GET /api/customers/duplicates',
    'POST /api/customers/duplicates/reviews',
    'GET /api/customers/merge/preview',
    'POST /api/customers/merge',
    'POST /api/customers/import/validate',
    'POST /api/customers/import',
    'GET /api/customers/export',
    'POST /api/customers/bulk-actions/preview',
    'POST /api/customers/bulk-actions/execute',
    'GET /api/customers/onboarding',
    'PATCH /api/customers/:id/onboarding',
    'GET /api/customers/:id/loads',
    'GET /api/customers/:id/tenders',
    'GET /api/customers/:id/documents',
    'GET /api/customers/:id/invoices',
    'GET /api/customers/:id/notes',
    'POST /api/customers/:id/notes',
    'PATCH /api/customers/:id/notes/:note_id',
    'GET /api/customers/:id/tasks',
    'POST /api/customers/:id/tasks'
)

$RequiredDocTerms = @(
    'Customers Route Documentation',
    'browser routes and API routes',
    'request fields',
    'response fields',
    'permissions',
    'stable errors',
    'audit requirements',
    'route dependencies',
    'Missing route documentation is a production blocker',
    'apiroutes.md',
    'docs/customers-release-blockers.md',
    'scripts/customers-route-documentation-check.ps1'
)

$RequiredRouteDocTerms = @(
    'Customer route documentation is maintained in `docs/customers-route-documentation.md`',
    'scripts/customers-route-documentation-check.ps1',
    'customer_route_documentation_entries',
    'request fields, response fields, permissions, stable errors, audit requirements, and route dependencies',
    'missing route documentation remains a customer production blocker'
)

$RequiredFrontendTerms = @(
    'CustomerRouteDocumentationEntry',
    'customer_route_documentation_entries',
    'request_fields',
    'response_fields',
    'permissions',
    'stable_errors',
    'audit_requirement',
    'dependencies',
    'customer_route_documentation_contract_covers_browser_and_api_routes'
)

$RequiredScriptTerms = @(
    'docs/customers-route-documentation.md',
    'apiroutes.md',
    'backend/src/api/customers.rs',
    'frontend/src/pages/customers.rs',
    'Customers route documentation contract passed.'
)

$ForbiddenDocTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend customer route documentation contract: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route documentation script: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($Docs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customer route docs missing route: $Route"
    }
    if ($RouteDocs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes missing route: $Route"
    }
    if ($Frontend.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend route contract missing route: $Route"
    }
}

foreach ($Route in $RequiredRoutes | Where-Object { $_ -like '* /api/customers*' }) {
    if ($Backend.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend source missing implemented route token: $Route"
    }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) {
        $Missing += "forbidden customer route docs term: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers route documentation contract passed.'
