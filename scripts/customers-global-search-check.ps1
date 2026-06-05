$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/search/providers.rs'
$SearchApiPath = Join-Path $Root 'backend/src/api/search.rs'
$FrontendPath = Join-Path $Root 'frontend/src/pages/search.rs'
$DocsPath = Join-Path $Root 'docs/customers-global-search.md'
$SearchVerificationPath = Join-Path $Root 'docs/search-verification.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$SearchApi = Get-Content -Raw -LiteralPath $SearchApiPath
$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$SearchVerification = Get-Content -Raw -LiteralPath $SearchVerificationPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredBackendTerms = @(
    'customer_global_search_provider_covers_profile_contact_location_identifier_and_owner_fields',
    'pub(crate) struct CustomerMatch',
    'legal_name: Option<String>',
    'dba_name: Option<String>',
    'account_owner: Option<String>',
    'contact_name: Option<String>',
    'location_city: Option<String>',
    'location_state: Option<String>',
    'external_identifier_match: Option<String>',
    'SearchScope::Customers',
    'scope.includes_customers()',
    '"search.network"',
    'legal_name ilike $1',
    'dba_name ilike $1',
    'account_owner ilike $1',
    'from contacts contact',
    "contact.entity_type = 'customer'",
    'contact.name ilike $1',
    'contact.email ilike $1',
    'from locations location',
    "location.entity_type = 'customer'",
    'location.city ilike $1',
    'location.state ilike $1',
    'from customer_external_identifiers identifier',
    'identifier.identifier_value ilike $1',
    "'Matched external identifier'",
    'and ($7::text is null or company_name = $7)',
    'Legal Name',
    'DBA',
    'Account Owner',
    'Primary Contact',
    'City',
    'State',
    'External Identifier',
    'format!("/customers/{}", customer.id)',
    'customer_search_summary'
)

$RequiredSearchApiTerms = @(
    'SearchScope::Customers',
    'has_permission(user, "search.network")',
    'provider.includes_scope(scope)',
    'filter_result_actions(user, &mut result)',
    'GET /api/search'
)

$RequiredFrontendTerms = @(
    '<option value="customers">"Customers"</option>',
    'scope.get() == "customers"',
    'can_use_scope(&user_permissions.get(), "customers")',
    'SearchResultType::Customer',
    'Self::Customer => "Customer"',
    'SearchResultType::Customer => "customer"',
    '"/customers/result-1"',
    'selected_result_actions'
)

$RequiredDocsTerms = @(
    'Customers Global Search Integration',
    '/search',
    'GET /api/search',
    'scope=customers',
    'scope=network',
    'legal name',
    'DBA',
    'contact name',
    'city',
    'state',
    'external id',
    'account owner',
    'href=/customers/:id',
    'Matched external identifier',
    'search.network',
    'company scope',
    'scripts/customers-global-search-check.ps1',
    'This adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.'
)

$RequiredVerificationTerms = @(
    'SV-03 Authenticated user searches customers',
    'legal name',
    'DBA',
    'contact',
    'city',
    'state',
    'external id',
    'account owner',
    'scope=customers',
    'Matched external identifier',
    '/customers/:customer_id'
)

$RequiredRouteTerms = @(
    'Customer global Search integration is documented in `docs/customers-global-search.md`',
    'scripts/customers-global-search-check.ps1',
    'GET /api/search?q={query}&scope=customers',
    'GET /api/search?q={query}&scope=network',
    'legal name, DBA, contact name/email/phone/role, city, state, external id, external reference, account owner',
    'href=/customers/:id',
    'Matched external identifier',
    'search.network',
    'This adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.'
)

$RequiredScriptTerms = @(
    'backend/src/search/providers.rs',
    'backend/src/api/search.rs',
    'frontend/src/pages/search.rs',
    'docs/customers-global-search.md',
    'docs/search-verification.md',
    'apiroutes.md',
    'Customers global search contract passed.'
)

$Missing = @()

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend customer global search provider: $Fragment"
    }
}

foreach ($Fragment in $RequiredSearchApiTerms) {
    if ($SearchApi.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend search api: $Fragment"
    }
}

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend search page: $Fragment"
    }
}

foreach ($Fragment in $RequiredDocsTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-global-search.md: $Fragment"
    }
}

foreach ($Fragment in $RequiredVerificationTerms) {
    if ($SearchVerification.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/search-verification.md: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($Routes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes.md: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customers global search script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers global search contract passed.'
