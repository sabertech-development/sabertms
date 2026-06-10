# Carrier Integration Contract Tests

## Scope

Test carrier list, detail, compliance, insurance, onboarding, document, lane, performance, payment profile, and webhook payload contracts. The production contract matrix is represented in the frontend by `CarrierIntegrationContractTestPolicy`, the fixture catalog is represented by `CarrierIntegrationContractFixture`, route coverage is checked by `carrier_integration_contract_test_policies`, fixture rows are rendered by `carrier_integration_contract_fixture_rows`, and the source/docs/route inventory gate is `scripts/carriers-integration-contract-tests-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_integration_contract_route_coverage` | Test carrier list, detail, compliance, insurance, onboarding, document, lane, performance, payment profile, and webhook payload contracts. | `carrier_integration_contract_fixture_missing` | `carrier_integration_contract_route_coverage_checked` |
| `carrier_integration_contract_version_required_fields` | Validate version and required fields for every supported response envelope and webhook payload. | `carrier_integration_contract_version_mismatch` | `carrier_integration_contract_version_checked` |
| `carrier_integration_contract_redaction_duplicate_failure` | Validate redaction, duplicate handling, and failure response behavior across reads, writes, imports, exports, duplicate review, payment, and webhook delivery. | `carrier_integration_contract_redaction_failed`; `carrier_integration_contract_duplicate_handling_failed` | `carrier_integration_contract_redaction_checked` |
| `carrier_integration_contract_external_provider_failure` | Cover external verification provider failure cases for FMCSA, insurance, identity, fraud, banking, document, tracking, and webhook providers. | `carrier_integration_contract_provider_failure_uncovered` | `carrier_integration_contract_provider_failure_checked` |
| `carrier_integration_contract_fixture_library` | Document contract fixtures with fixture key, route family, contract version, required fields, redaction assertions, duplicate handling, failure behavior, provider failure case, and fixture path. | `carrier_integration_contract_fixture_missing` | `carrier_integration_contract_fixture_documented` |
| `carrier_integration_contract_audit` | Audit contract-test and fixture coverage changes before production signoff. | `carrier_integration_contract_audit_failed` | `carrier_integration_contract_audit` |

## Fixture Library

Document contract fixtures for these fixture keys:

| Fixture key | Route family | Fixture path | Provider failure |
| --- | --- | --- | --- |
| `carrier_list` | `GET /api/carriers` | `fixtures/carriers/integration/carrier_list.valid.json` | none |
| `carrier_detail` | `GET /api/carriers/:id` | `fixtures/carriers/integration/carrier_detail.valid.json` | none |
| `carrier_compliance` | `GET /api/carriers/:id/compliance` | `fixtures/carriers/integration/carrier_compliance.provider_failed.json` | FMCSA unavailable |
| `carrier_insurance` | `GET /api/carriers/:id/insurance` | `fixtures/carriers/integration/carrier_insurance.provider_timeout.json` | insurance provider timeout |
| `carrier_onboarding` | `GET /api/carriers/:id/onboarding` | `fixtures/carriers/integration/carrier_onboarding.stale_provider.json` | external verification stale response |
| `carrier_document` | `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents` | `fixtures/carriers/integration/carrier_document.scanner_failed.json` | document scanner unavailable |
| `carrier_lane` | `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id` | `fixtures/carriers/integration/carrier_lane.duplicate.json` | none |
| `carrier_performance` | `GET /api/carriers/:id/performance` | `fixtures/carriers/integration/carrier_performance.provider_malformed.json` | tracking provider malformed response |
| `carrier_payment_profile` | `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `PATCH /api/carriers/:id` | `fixtures/carriers/integration/carrier_payment_profile.provider_failed.json` | bank verification provider unavailable |
| `carrier_webhook_payload` | carrier API subscription webhook payload and delivery history | `fixtures/carriers/integration/carrier_webhook_payload.receiver_failed.json` | webhook receiver unavailable |

## Assertions

Validate version, required fields, redaction, duplicate handling, and failure response behavior. Every fixture must use `contract_version=carriers.v1`, include required fields, list redaction assertions, describe duplicate handling, and document stable failure response behavior. Required redaction coverage includes payment fields, banking, tax, factoring, remittance, risk notes, restricted contacts, internal compliance notes, document private metadata, customer-specific notes, internal score notes, payload credentials, and private notes.

## External Provider Failures

Cover external verification provider failure cases for compliance verification, insurance verification, authority verification, onboarding verification, document scanning, tracking providers, bank verification, identity, fraud, and webhook receivers. Provider fixtures must classify timeout, unavailable, malformed response, stale response, duplicate callback, unauthorized callback, retryability, redaction state, and stable error behavior.

## Audit Requirements

Audit fixture and contract-test changes through `carrier_integration_contract_route_coverage_checked`, `carrier_integration_contract_version_checked`, `carrier_integration_contract_redaction_checked`, `carrier_integration_contract_provider_failure_checked`, `carrier_integration_contract_fixture_documented`, and `carrier_integration_contract_audit`. Evidence must include actor, company, route, fixture key, route family, assertion set, stable error, provider failure class, changed fields, correlation id, and redaction state without credentials, tokens, raw provider payloads, SQL, stack traces, or cross-company identifiers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-integration-contract-tests-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
