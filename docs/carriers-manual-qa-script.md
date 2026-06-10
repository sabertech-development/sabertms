# Carrier Manual QA Script

## Scope

Carrier manual QA script verifies production-ready carrier workflows with route-backed data, no demo rows, permissioned controls, stable errors, and documented expected results. It is represented in the frontend by `CarrierManualQaPolicy` and `CarrierManualQaScenario`, checked by `carrier_manual_qa_policies`, surfaced by `carrier_manual_qa_rows`, and verified by `scripts/carriers-manual-qa-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_manual_qa_workflow_coverage` | Cover list, filters, sort, selection, inspector, create, edit, contacts, compliance, insurance, documents, lanes, equipment, onboarding, performance, rates, import, export, and permissions. | `carrier_manual_qa_workflow_missing` | `carrier_manual_qa_workflows_reviewed` |
| `carrier_manual_qa_negative_tests` | Include negative tests for unauthorized fields and cross-company access. | `carrier_manual_qa_negative_test_missing` | `carrier_manual_qa_negative_tests_recorded` |
| `carrier_manual_qa_viewport_matrix` | Include mobile and desktop checks. | `carrier_manual_qa_viewport_missing` | `carrier_manual_qa_viewport_evidence_recorded` |
| `carrier_manual_qa_expected_results` | Document expected results. | `carrier_manual_qa_expected_result_missing` | `carrier_manual_qa_expected_results_documented` |
| `carrier_manual_qa_route_impact` | List every carrier route touched by manual QA scenarios. | `carrier_manual_qa_route_impact_missing` | `carrier_manual_qa_route_impact_documented` |

## Required Scenarios

1. `list, filters, sort, selection`
   - Run on desktop and mobile.
   - Open `/carriers`, apply text/status/equipment/compliance/insurance/owner/risk/region filters, sort directory columns, select a carrier, and clear filters.
   - Expected result: directory renders company-scoped rows or safe empty state, filters update visible rows, sort order is stable, selected carrier is highlighted, no demo rows appear, and pagination remains bounded.
   - Negative tests: cross-company carrier rows do not appear; unpermissioned export control is hidden or disabled.

2. `inspector`
   - Run on desktop and mobile.
   - Select an in-company carrier and review profile, contacts, compliance, insurance, documents, lanes, onboarding, performance, rates, tasks, and claims sections.
   - Expected result: inspector hydrates route-backed sections, restricted values are redacted without permission, section counts match API evidence, and no browser-invented fallback rows appear.
   - Negative tests: guessed cross-company carrier id returns stable not_found or forbidden behavior; restricted tax, banking, rate, claim, and risk-note fields stay redacted.

3. `create, edit, permissions`
   - Run on desktop and mobile.
   - Create a carrier, edit profile fields, and repeat as read-only or unauthorized role.
   - Expected result: authorized create and edit show validation, CSRF/idempotency behavior, audit-safe success state, and refreshed route-backed data.
   - Negative tests: read-only role cannot create; unauthorized role cannot edit restricted fields; cross-company profile mutation is rejected.

4. `contacts, documents, lanes, equipment`
   - Run on desktop and mobile.
   - Add/edit contacts, review document metadata and virus scan state, add/edit lanes, and verify equipment labels.
   - Expected result: contacts, documents, lanes, and equipment changes are route-backed, bounded, audited where mutable, and visible without layout overlap.
   - Negative tests: unauthorized role cannot add contact, document, or lane; restricted document values are redacted; cross-company document or lane id is rejected.

5. `compliance, insurance, onboarding`
   - Run on desktop and mobile.
   - Review compliance state, authority state, insurance policies, assignment blockers, onboarding readiness, approvals, block, restore, and holds.
   - Expected result: workflows show current verification state, block unsafe assignment, audit mutations, and surface stable denial for unauthorized changes.
   - Negative tests: unauthorized role cannot bypass compliance hold; unauthorized role cannot bypass insurance hold; cross-company onboarding action is rejected.

6. `performance, rates, import, export`
   - Run on desktop and mobile.
   - Open performance, review rates with permissioned and unpermissioned roles, run import validation with valid and invalid rows, and run export with permitted role.
   - Expected result: performance hydrates without restricted financial leaks, rates are permission-gated, import validation does not create records, export is scoped and redacted, and expected errors are stable.
   - Negative tests: unauthorized role cannot view restricted rate or financial fields; unauthorized role cannot export restricted values; cross-company import or export data is rejected or absent.

7. `duplicate review, merge, claims, tasks, history`
   - Run on desktop and mobile.
   - Review duplicate candidates, duplicate review decision, merge confirmation, claims/incidents, tasks, load history, tender history, and communication history.
   - Expected result: duplicate, merge, claims, tasks, and history workflows use route-backed data, destructive actions require permission and confirmation, and history rows stay read-only and company-scoped.
   - Negative tests: read-only role cannot merge carriers; unauthorized role cannot edit claims/incidents or tasks; cross-company history, claim, task, or duplicate id is rejected.

## Evidence Template

For each scenario, record route, viewport, browser, role, company-safe carrier id or safe empty-state path, steps completed, expected result, actual result, pass/fail status, stable error when applicable, redaction state, audit evidence when applicable, defect link when present, reviewer, and reviewed_at. Evidence must never include credentials, raw tax values, banking values, restricted notes, raw provider payloads, or cross-company data.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-manual-qa-check.ps1` to verify the source contract, documentation contract, expected results, negative checks, viewport matrix, and route inventory remain aligned.
