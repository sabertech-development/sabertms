# Shipper Manual QA Script

## Scope

Shipper manual QA script verifies production-ready Shipper workflows with route-backed data, no demo rows, permissioned controls, stable errors, and documented expected results. It is represented in the frontend by `ShipperManualQaPolicy` and `ShipperManualQaScenario`, checked by `shipper_manual_qa_policies`, returned by `shipper_manual_qa_scenarios`, checked for negative coverage by `shipper_manual_qa_scenario_has_negative_coverage`, surfaced by `shipper_manual_qa_rows`, and verified by `scripts/shippers-manual-qa-check.ps1`.

This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

Each `ShipperManualQaScenario` entry records `scenario_key`, `workflow`, `viewport_scope`, `role_scope`, `steps`, `expected_result`, `negative_checks`, `evidence_required`, and `route_impact`.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_manual_qa_workflow_coverage` | Cover list, filters, sort, selection, inspector, create, edit, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, import, export, and permissions. | `shipper_manual_qa_workflow_missing` | `shipper_manual_qa_workflows_reviewed` |
| `shipper_manual_qa_negative_tests` | Include negative tests for unauthorized fields and cross-company access. | `shipper_manual_qa_negative_test_missing` | `shipper_manual_qa_negative_tests_recorded` |
| `shipper_manual_qa_viewport_matrix` | Include mobile and desktop checks. | `shipper_manual_qa_viewport_missing` | `shipper_manual_qa_viewport_evidence_recorded` |
| `shipper_manual_qa_expected_results` | Document expected results. | `shipper_manual_qa_expected_result_missing` | `shipper_manual_qa_expected_results_documented` |
| `shipper_manual_qa_route_impact` | List every Shipper route touched by manual QA scenarios. | `shipper_manual_qa_route_impact_missing` | `shipper_manual_qa_route_impact_documented` |

## Required Scenarios

1. `list, filters, sort, selection`
   - Run on desktop and mobile.
   - Open `/shippers`, apply text, status, appointment, flag, owner, and customer filters, sort directory columns, select a Shipper, and clear filters.
   - Expected result: directory renders company-scoped rows or safe empty state, filters update rows, sort order is stable, selected Shipper is highlighted, no demo rows appear, and pagination remains bounded.
   - Negative tests: cross-company Shipper rows do not appear; unauthorized export control is hidden or disabled.

2. `inspector`
   - Run on desktop and mobile.
   - Select an in-company Shipper and review profile, linked customers, pickup locations, contacts, pickup rules, access rules, commodity rules, documents, load defaults, performance, risk, and data quality sections.
   - Expected result: inspector hydrates route-backed sections, restricted instructions and document requirements are redacted without permission, counts match API evidence, and no browser-invented fallback rows appear.
   - Negative tests: guessed cross-company Shipper id returns stable not_found or forbidden behavior; unauthorized role cannot view restricted instructions or protected document requirements.

3. `create, edit, linked customers`
   - Run on desktop and mobile.
   - Create a Shipper, edit profile fields, verify linked customer evidence, and retry as read-only or unauthorized role.
   - Expected result: authorized create and edit show validation, CSRF/idempotency behavior, audit-safe success state, linked customer evidence, and refreshed route-backed data.
   - Negative tests: read-only role cannot create; unauthorized role cannot edit linked customer or protected fields; cross-company mutation is rejected.

4. `pickup locations, contacts, pickup rules`
   - Run on desktop and mobile.
   - Add/edit pickup locations, add/edit contacts, review/update pickup rules and appointment rules, and verify unauthorized roles see read-only or denied states.
   - Expected result: pickup locations, contacts, pickup rules, and appointment rules are route-backed, bounded, audited where mutable, and visible without layout overlap.
   - Negative tests: unauthorized role cannot mutate pickup rules; unauthorized role cannot add pickup location or contact; cross-company location, contact, or pickup rule id is rejected.

5. `access rules, commodity rules, documents`
   - Run on desktop and mobile.
   - Review/update access rules, geofences, restricted instructions, commodity rules, packaging rules, document requirements, and document metadata.
   - Expected result: access, commodity, packaging, document requirement, and document workflows are route-backed, permission-gated, audited where mutable, and redacted for restricted values.
   - Negative tests: unauthorized role cannot mutate access rules or commodity rules; unauthorized role cannot view restricted instructions; cross-company document or rule id is rejected.

6. `load defaults, import, export`
   - Run on desktop and mobile.
   - Review/update load defaults and required reference rules, run import validation with valid and invalid rows, run import with permitted role, and run export with permitted role.
   - Expected result: load defaults and reference rules are permission-gated, import validation does not create records, import is audited, export is scoped and redacted, and expected errors are stable.
   - Negative tests: unauthorized role cannot mutate load defaults; unauthorized role cannot export restricted values; cross-company import or export data is rejected or absent.

7. `permissions, unauthorized, cross-company`
   - Run on desktop and mobile.
   - Verify permissioned controls for block, restore, needs-review, archive, duplicate review, merge, and tasks; attempt unauthorized mutations and cross-company reads/writes.
   - Expected result: permissioned workflows use route-backed data, destructive actions require permission and confirmation, unauthorized requests return stable denial, and cross-company rows never hydrate.
   - Negative tests: unauthorized role cannot block, archive, merge, or create tasks; cross-company Shipper detail, task, duplicate, block, archive, or merge id is rejected.

## Evidence Template

For each scenario, record route, viewport, browser, role, company-safe Shipper id or safe empty-state path, steps completed, expected result, actual result, pass/fail status, stable error when applicable, redaction state, audit evidence when applicable, defect link when present, reviewer, and reviewed_at. Evidence must never include credentials, restricted instructions, raw customer notes, private contacts, raw EDI/API payloads, or cross-company data.

## Route Inventory

Browser route coverage includes `/shippers`.

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-manual-qa-check.ps1` to verify the source contract, `docs/shippers-manual-qa-script.md` documentation contract, expected results, negative checks, viewport matrix, and route inventory remain aligned. Expected local gate output is `Shippers manual QA contract passed.`
