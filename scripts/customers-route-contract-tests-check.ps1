$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$BackendPath = Join-Path $Root 'backend/src/api/customers.rs'
$DocsPath = Join-Path $Root 'docs/customers-route-contract-tests.md'
$RouteDocsPath = Join-Path $Root 'docs/customers-route-documentation.md'
$RoutesPath = Join-Path $Root 'apiroutes.md'

$Backend = Get-Content -Raw -LiteralPath $BackendPath
$Docs = Get-Content -Raw -LiteralPath $DocsPath
$RouteDocs = Get-Content -Raw -LiteralPath $RouteDocsPath
$Routes = Get-Content -Raw -LiteralPath $RoutesPath
$ScriptSource = if ($PSCommandPath) { Get-Content -Raw -LiteralPath $PSCommandPath } else { '' }

$RequiredBackendTerms = @(
    'customer_route_contract_test_suite_covers_required_routes_envelopes_errors_redaction_and_tenant_isolation',
    'customer_list_route_contract_supports_filters_sort_cursor_envelope_and_redaction',
    'customer_detail_route_contract_hydrates_bounded_sections_and_rejects_cross_company_ids',
    'customer_create_route_contract_requires_validation_duplicates_and_audit',
    'customer_update_route_contract_is_tenant_scoped_and_audited',
    'customer_contacts_route_contract_supports_crud_validation_and_audit',
    'customer_location_update_route_contract_validates_inactive_and_audits',
    'customer_billing_rules_route_contract_validates_and_audits',
    'customer_document_history_route_contract_links_requirements_and_redacts_sensitive_names',
    'customer_document_requirements_route_contract_validates_links_and_audits',
    'customer_service_rules_route_contract_validates_links_and_audits',
    'customer_tender_rules_route_contract_validates_links_and_audits',
    'customer_contracts_route_contract_lists_status_dates_documents_and_pricing_links',
    'customer_import_validation_route_contract_is_csv_row_level_and_validation_only',
    'customer_import_execution_route_contract_requires_token_idempotency_and_audit',
    'customer_export_route_contract_respects_filters_permissions_redaction_and_audit',
    'customer_audit_route_contract_covers_all_mutations_and_idempotency',
    'CUSTOMER_VALIDATION_ERROR_CODES',
    'customer_validation_error_known',
    'customer_permission_denied',
    'customer_cross_company_forbidden',
    'missing_company_scope',
    'redact_customer_credit_fields',
    'redact_customer_list_credit_fields',
    'redact_customer_export_record',
    'redact_customer_activity_records',
    'where company_name = $1',
    'where id = $1 and company_name = $2'
)

$RequiredRoutes = @(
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
    'GET /api/customers/:id/documents',
    'GET /api/customers/:id/documents/requirements',
    'PUT /api/customers/:id/documents/requirements',
    'GET /api/customers/:id/service-rules',
    'PUT /api/customers/:id/service-rules',
    'GET /api/customers/:id/tender-rules',
    'PUT /api/customers/:id/tender-rules',
    'GET /api/customers/:id/contracts',
    'POST /api/customers/import/validate',
    'POST /api/customers/import',
    'GET /api/customers/export',
    'GET /api/customers/:id/activity'
)

$RequiredEnvelopeTerms = @(
    'CustomerListResponse',
    'CustomerDetailResponse',
    'CustomerCreateResponse',
    'CustomerUpdateResponse',
    'CustomerContactsResponse',
    'CustomerLocationsResponse',
    'CustomerBillingRulesResponse',
    'CustomerDocumentHistoryResponse',
    'CustomerDocumentRequirementsResponse',
    'CustomerServiceRulesResponse',
    'CustomerTenderRulesResponse',
    'CustomerContractsResponse',
    'CustomerImportValidationResponse',
    'CustomerImportResponse',
    'customer_export_csv_response',
    'CustomerActivityResponse'
)

$RequiredDocsTerms = @(
    'Customers Route Contract Tests',
    'list, detail, create, edit, contacts, locations, billing, documents, service rules, tender rules, contracts, import, export, and audit routes',
    'Response Envelopes',
    'Stable Error Codes',
    'Permission Redaction',
    'Tenant Isolation',
    'CUSTOMER_VALIDATION_ERROR_CODES',
    'customer_route_contract_test_suite_covers_required_routes_envelopes_errors_redaction_and_tenant_isolation',
    'scripts/customers-route-contract-tests-check.ps1',
    'This adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.'
)

$RequiredRouteDocTerms = @(
    'Customer route contract tests are documented in `docs/customers-route-contract-tests.md`',
    'scripts/customers-route-contract-tests-check.ps1',
    'response envelopes, stable error codes, permission redaction, and tenant isolation',
    'customer_route_contract_test_suite_covers_required_routes_envelopes_errors_redaction_and_tenant_isolation',
    'list, detail, create, edit, contacts, locations, billing, documents, service rules, tender rules, contracts, import, export, and audit routes'
)

$RequiredScriptTerms = @(
    'backend/src/api/customers.rs',
    'docs/customers-route-contract-tests.md',
    'docs/customers-route-documentation.md',
    'apiroutes.md',
    'Customers route contract tests contract passed.'
)

$Missing = @()

foreach ($Fragment in $RequiredBackendTerms + $RequiredRoutes + $RequiredEnvelopeTerms) {
    if ($Backend.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "backend customer route contract tests: $Fragment"
    }
}

foreach ($Fragment in $RequiredDocsTerms + $RequiredRoutes + $RequiredEnvelopeTerms) {
    if ($Docs.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-route-contract-tests.md: $Fragment"
    }
}

foreach ($Fragment in $RequiredRouteDocTerms + $RequiredRoutes) {
    if ($Routes.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "apiroutes.md: $Fragment"
    }
}

foreach ($Route in $RequiredRoutes) {
    if ($RouteDocs.IndexOf($Route, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "docs/customers-route-documentation.md missing route: $Route"
    }
}

foreach ($Fragment in $RequiredScriptTerms) {
    if ($ScriptSource.IndexOf($Fragment, [StringComparison]::OrdinalIgnoreCase) -lt 0) {
        $Missing += "customers route contract tests script: $Fragment"
    }
}

if ($Missing.Count -gt 0) {
    $Missing | ForEach-Object { Write-Error $_ }
    exit 1
}

Write-Output 'Customers route contract tests contract passed.'
