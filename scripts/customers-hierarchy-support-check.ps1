$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$DocsPath = Join-Path $Root 'docs/customers-hierarchy-support.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/customers.rs'
$MigrationPath = Join-Path $Root 'backend/migrations/0167_customer_hierarchy_support.sql'

$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RoutesPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Migration = Get-Content -Raw -LiteralPath $MigrationPath
$Implementation = "$Backend`n$Frontend`n$Migration"
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredTerms = @(
    'parent accounts',
    'child accounts',
    'divisions',
    'bill-to customers',
    'shipper relationships',
    'Hierarchy'
)

$RequiredImplementationTerms = @(
    'customer_hierarchy_relationships',
    'parent_account',
    'child_account',
    'division',
    'bill_to',
    'shipper',
    'prevent_customer_hierarchy_cycle',
    'customer_hierarchy_cycle_guard',
    'customer_hierarchy_would_create_cycle',
    'customer_hierarchy_query_failed',
    'GET /api/customers/:id'
)

$RequiredDocTerms = @(
    'Customers Hierarchy Support',
    'parent accounts render',
    'child accounts render',
    'Divisions render',
    'Bill-to customers render',
    'Shipper relationships render',
    'circular parent-child relationship is blocked',
    'cross-company hierarchy relationship is blocked'
)

$RequiredRouteTerms = @(
    'Customer hierarchy support is documented in `docs/customers-hierarchy-support.md`',
    'scripts/customers-hierarchy-support-check.ps1',
    'parent accounts, child accounts, divisions, bill-to customers, and shipper relationships',
    'customer_hierarchy_relationships',
    'customer_hierarchy_would_create_cycle',
    'prevent_customer_hierarchy_cycle',
    'GET /api/customers/:id'
)

$RequiredScriptTerms = @(
    'docs/customers-hierarchy-support.md',
    'backend/migrations/0167_customer_hierarchy_support.sql',
    'frontend/src/pages/customers.rs',
    'Customers hierarchy support contract passed.'
)

$ForbiddenDocTerms = @(
    'password=',
    'secret=',
    'token=',
    'authorization:',
    'postgres://actual'
)

$Missing = @()
foreach ($Fragment in $RequiredTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "hierarchy docs: $Fragment" }
}

foreach ($Fragment in $RequiredImplementationTerms) {
    if ($Implementation.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "implementation hierarchy term: $Fragment" }
}

foreach ($Fragment in $RequiredDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "hierarchy docs: $Fragment" }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($RouteDocs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "apiroutes: $Fragment" }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) { $Missing += "hierarchy script: $Fragment" }
}

foreach ($Fragment in $ForbiddenDocTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -ge 0) { $Missing += "forbidden hierarchy docs term: $Fragment" }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers hierarchy support contract passed.'
