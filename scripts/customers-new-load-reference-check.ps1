$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$FrontendPath = Join-Path $Root 'frontend/src/pages/loads.rs'
$BackendPath = Join-Path $Root 'backend/src/api/loadboard.rs'
$CustomersBackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$DocsPath = Join-Path $Root 'docs/customers-new-load-reference-integration.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'
$CustomersTasksPath = Join-Path $Root 'customers.md'

$Frontend = Get-Content -Raw -LiteralPath $FrontendPath
$Backend = Get-Content -Raw -LiteralPath $BackendPath
$CustomersBackend = Get-Content -Raw -LiteralPath $CustomersBackendPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$CustomersTasks = Get-Content -Raw -LiteralPath $CustomersTasksPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredFrontendTerms = @(
    'NewLoadCustomerLookupRecord',
    'credit_status: Option<String>',
    'credit_hold_reason: Option<String>',
    'status_reason: Option<String>',
    'load_creation_blocked: bool',
    'setup_blockers: Vec<NewLoadCustomerSetupIssue>',
    'data_quality_issues: Vec<NewLoadCustomerSetupIssue>',
    'NewLoadCustomerSetupIssue',
    'customer_load_creation_blocked',
    'customer_setup_warning',
    'customer_required_reference_types',
    'new_load_apply_customer_selection',
    'new_load_customer_blocks_creation',
    'new_load_customer_setup_reason',
    'new_load_customer_setup_codes',
    'new_load_apply_customer_defaults',
    'new_load_reference_rule_errors(draft, &draft.customer_required_reference_types)',
    'missing_required_reference',
    'new_load_customer_lookup_uses_real_customer_route_and_preserves_selected_id',
    'new_load_customer_selection_blocks_customer_setup_that_prevents_load_creation',
    'new_load_create_submission_plan',
    'NEW_LOAD_CUSTOMERS_ROUTE',
    'POST /api/loadboard/loads'
)

$RequiredBackendTerms = @(
    'validate_create_load_references_for_company(db, company_name, &request).await',
    'customer_reference_state_for_company',
    'CustomerReferenceState::Blocked',
    'CustomerReferenceState::CreditHold',
    'customer_load_creation_blocked',
    'customer_not_found',
    'missing_required_reference',
    'create_load_required_reference_types',
    'validate_create_load_reference_rules',
    'customer_reference_rules',
    'where id = $1 and company_name = $2'
)

$RequiredCustomersBackendTerms = @(
    'load_creation_blocked',
    'setup_blockers',
    'data_quality_issues',
    'load_defaults',
    'reference_requirements',
    'credit_status',
    'credit_hold_reason',
    'customer_billing_rules',
    'customer_service_rules'
)

$RequiredDocsTerms = @(
    'Customers New Load Reference Integration',
    'GET /api/customers?q={query}&limit=8',
    'POST /api/loadboard/loads',
    'load_defaults',
    'required reference types',
    'billing',
    'service',
    'credit',
    'customer_load_creation_blocked',
    'customer_setup_warning',
    'missing_required_reference',
    'preserved',
    'scripts/customers-new-load-reference-check.ps1',
    'This adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.'
)

$RequiredRouteTerms = @(
    'Customer New Load reference integration is documented in `docs/customers-new-load-reference-integration.md`',
    'scripts/customers-new-load-reference-check.ps1',
    'load_defaults',
    'required reference types',
    'setup blockers',
    'billing/service setup warnings',
    'credit hold warnings',
    'load_creation_blocked',
    'customer_load_creation_blocked',
    'customer_setup_warning',
    'missing_required_reference',
    'validate_create_load_references_for_company',
    'customer_reference_state_for_company',
    'This adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.'
)

$RequiredScriptTerms = @(
    'frontend/src/pages/loads.rs',
    'backend/src/api/loadboard.rs',
    'backend/src/api/customers.rs',
    'docs/customers-new-load-reference-integration.md',
    'apiroutes.md',
    'customers.md',
    'Customers New Load reference integration contract passed.'
)

$Missing = @()

foreach ($Fragment in $RequiredFrontendTerms) {
    if ($Frontend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "frontend New Load customer reference integration: $Fragment"
    }
}

foreach ($Fragment in $RequiredBackendTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend load create customer reference integration: $Fragment"
    }
}

foreach ($Fragment in $RequiredCustomersBackendTerms) {
    if ($CustomersBackend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend customer lookup data: $Fragment"
    }
}

foreach ($Fragment in $RequiredDocsTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-new-load-reference-integration.md: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteTerms) {
    if ($Routes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes.md: $Fragment"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customers new load reference script: $Fragment"
    }
}

if ($CustomersTasks.IndexOf('Add New Load customer reference integration', [StringComparison]::OrdinalIgnoreCase) -ge 0) {
    $Missing += 'customers.md still contains completed New Load customer reference task'
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers New Load reference integration contract passed.'
