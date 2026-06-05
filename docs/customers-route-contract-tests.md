# Customers Route Contract Tests

Customer route contract tests protect the implemented Customers API surface from drifting away from production requirements. The aggregate backend guard is `customer_route_contract_test_suite_covers_required_routes_envelopes_errors_redaction_and_tenant_isolation`, and the executable source gate is `scripts/customers-route-contract-tests-check.ps1`.

## Route Families

The contract suite covers list, detail, create, edit, contacts, locations, billing, documents, service rules, tender rules, contracts, import, export, and audit routes.

Required route tokens include `GET /api/customers`, `GET /api/customers/:id`, `POST /api/customers`, `PATCH /api/customers/:id`, `GET /api/customers/:id/contacts`, `POST /api/customers/:id/contacts`, `PATCH /api/customers/:id/contacts/:contact_id`, `GET /api/customers/:id/locations`, `POST /api/customers/:id/locations`, `PATCH /api/customers/:id/locations/:location_id`, `GET /api/customers/:id/billing-rules`, `PUT /api/customers/:id/billing-rules`, `GET /api/customers/:id/documents`, `GET /api/customers/:id/documents/requirements`, `PUT /api/customers/:id/documents/requirements`, `GET /api/customers/:id/service-rules`, `PUT /api/customers/:id/service-rules`, `GET /api/customers/:id/tender-rules`, `PUT /api/customers/:id/tender-rules`, `GET /api/customers/:id/contracts`, `POST /api/customers/import/validate`, `POST /api/customers/import`, `GET /api/customers/export`, and `GET /api/customers/:id/activity`.

## Response Envelopes

Route-specific contract tests validate stable response envelopes for `CustomerListResponse`, `CustomerDetailResponse`, `CustomerCreateResponse`, `CustomerUpdateResponse`, `CustomerContactsResponse`, `CustomerLocationsResponse`, `CustomerBillingRulesResponse`, `CustomerDocumentHistoryResponse`, `CustomerDocumentRequirementsResponse`, `CustomerServiceRulesResponse`, `CustomerTenderRulesResponse`, `CustomerContractsResponse`, `CustomerImportValidationResponse`, `CustomerImportResponse`, `customer_export_csv_response`, and `CustomerActivityResponse`.

## Stable Error Codes

The suite ties route validation to stable error codes through `CUSTOMER_VALIDATION_ERROR_CODES`, `customer_validation_error_known`, customer permission denial labels, cross-company denial labels, duplicate/import/export labels, and route-owned validation tests. Missing or renamed error labels are treated as production contract failures.

## Permission Redaction

Permission redaction is verified through list, detail, export, document, activity, invoice, claim, dispute, scorecard, privacy classification, and external identifier contract coverage. Restricted credit, financial, identifier, EDI/API, document, and activity fields must remain redacted unless the session has the required customer permission.

## Tenant Isolation

Tenant isolation is verified by route tests and source contracts that require authenticated company scope, `where company_name = $1`, `where id = $1 and company_name = $2`, `missing_company_scope`, and `customer_cross_company_forbidden` behavior. Create, edit, contacts, locations, billing, documents, service rules, tender rules, contracts, import, export, and audit routes must preserve company-scoped access.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/customers-route-contract-tests-check.ps1` after changing customer routes, response envelopes, stable error codes, permission redaction, tenant isolation, route documentation, or customer route contract tests.

This adds no backend route, IBM deployment route, external publication route, or STLoads mutation path.
