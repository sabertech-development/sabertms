# Carrier Test Fixture Strategy

## Scope

Carrier test fixture strategy creates realistic non-demo fixtures for local and automated tests. Cover active, onboarding, blocked, compliance hold, insurance hold, do-not-use, preferred, poor tracking, hazmat, factoring, and fraud-review carriers. Ensure fixtures never use real carrier, contact, banking, credential, or financial data. Document fixture refresh process.

The strategy is represented in the frontend by `CarrierTestFixtureStrategyPolicy` and `CarrierTestFixtureScenario`, checked by `carrier_test_fixture_strategy_policies`, surfaced by `carrier_test_fixture_rows`, and verified by `scripts/carriers-test-fixture-strategy-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_test_fixture_non_demo_realistic_data` | Create realistic non-demo fixtures for local and automated tests. | `carrier_test_fixture_non_demo_missing` | `carrier_test_fixture_non_demo_reviewed` |
| `carrier_test_fixture_required_scenarios` | Cover active, onboarding, blocked, compliance hold, insurance hold, do-not-use, preferred, poor tracking, hazmat, factoring, and fraud-review carriers. | `carrier_test_fixture_scenario_missing` | `carrier_test_fixture_scenarios_reviewed` |
| `carrier_test_fixture_no_real_data` | Ensure fixtures never use real carrier, contact, banking, credential, or financial data. | `carrier_test_fixture_real_data_forbidden` | `carrier_test_fixture_real_data_screened` |
| `carrier_test_fixture_refresh_process` | Document fixture refresh process. | `carrier_test_fixture_refresh_missing` | `carrier_test_fixture_refresh_reviewed` |
| `carrier_test_fixture_local_automated_scope` | Keep fixtures scoped to local and automated tests. | `carrier_test_fixture_scope_missing` | `carrier_test_fixture_scope_reviewed` |
| `carrier_test_fixture_route_impact` | Document route impact for every carrier test fixture scenario. | `carrier_test_fixture_route_impact_missing` | `carrier_test_fixture_route_impact_documented` |

## Scenario Matrix

| Scenario | Fixture key | Required records | Automated test use |
| --- | --- | --- | --- |
| `active` | `carrier_fixture_active` | Carrier profile, dispatch contact, lane, insurance, compliance, performance. | List contract, detail contract, assignment eligibility, export redaction. |
| `onboarding` | `carrier_fixture_onboarding` | Carrier profile, onboarding checklist, packet, approval, task. | Onboarding contract, approval contract, task routing, manual QA seed. |
| `blocked` | `carrier_fixture_blocked` | Carrier profile, block reason, restore eligibility, audit evidence. | Block contract, restore contract, permission denial, assignment blocker. |
| `compliance hold` | `carrier_fixture_compliance_hold` | Carrier profile, compliance hold, authority, document, task. | Compliance contract, authority contract, hold gating, document redaction. |
| `insurance hold` | `carrier_fixture_insurance_hold` | Carrier profile, insurance hold, policy, certificate document, task. | Insurance contract, document contract, expiration warning, assignment blocker. |
| `do-not-use` | `carrier_fixture_do_not_use` | Carrier profile, do-not-use status, risk note, block state, audit evidence. | Assignment denial, status contract, block contract, audit redaction. |
| `preferred` | `carrier_fixture_preferred` | Carrier profile, preferred lane, performance, rate, contact. | Preferred assignment, lane contract, performance contract, rate redaction. |
| `poor tracking` | `carrier_fixture_poor_tracking` | Carrier profile, performance snapshot, load history, tender history, task. | Performance warning, tracking degradation, task routing, history redaction. |
| `hazmat` | `carrier_fixture_hazmat` | Carrier profile, hazmat equipment, compliance evidence, insurance evidence, document. | Hazmat eligibility, compliance gate, insurance gate, document redaction. |
| `factoring` | `carrier_fixture_factoring` | Carrier profile, payment profile, factoring label, rate agreement, packet. | Payment redaction, rate contract, packet contract, export redaction. |
| `fraud-review` | `carrier_fixture_fraud_review` | Carrier profile, fraud review state, identity mismatch, block state, task, audit evidence. | Fraud gate, identity redaction, block contract, duplicate review, audit redaction. |

## Safety Rules

Fixtures must use `fixture_scope=local_test` or `fixture_scope=automated_test`. They must not hydrate production directories, imports, exports, assignment decisions, compliance automation, insurance verification, payment workflows, customer notifications, STLoads records, provider integrations, or audit evidence outside local and automated tests.

Fixtures must never use real carrier, contact, banking, credential, or financial data. Forbidden fixture data includes real carrier names, real MC numbers, real DOT numbers, real SCAC values, real contacts, real phone numbers, real emails, real bank account values, real routing numbers, real factoring companies, credentials, tokens, API keys, real rates, real payment details, real claim details, raw document contents, raw export bodies, raw provider payloads, SQL, stack traces, and cross-company data.

Synthetic fixture values must be clearly marked as test-only, company-scoped, sanitized, and non-demo. Demo rows, placeholder carriers, fake production audit rows, browser-invented records, and unrestricted financial values are not valid fixture evidence.

## Refresh Process

Refresh fixtures when carrier route contracts, schema fields, reference data, permission rules, redaction rules, import/export formats, onboarding flow, compliance rules, insurance rules, payment rules, fraud review, duplicate review, merge behavior, or task routing changes.

Fixture refresh evidence must include fixture key, scenario, source schema version, route contract version, sanitizer version, changed fields, redaction checklist, no-real-data scan result, reviewer, reviewed_at, affected routes, and approve or block decision.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-test-fixture-strategy-check.ps1` to verify the source contract, documentation contract, required fixture scenarios, no-real-data guard, refresh process, local/automated scope, and route inventory remain aligned.
