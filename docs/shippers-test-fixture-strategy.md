# Shipper Test Fixture Strategy

## Scope

`docs/shippers-test-fixture-strategy.md` defines the Shippers test fixture strategy. Create realistic non-demo fixtures for local and automated tests. Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers. Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data. Document fixture refresh process.

The fixture strategy contract is represented in the frontend by `ShipperTestFixtureStrategyPolicy` and `ShipperTestFixtureProfile`, checked by `shipper_test_fixture_strategy_policies`, returned by `shipper_test_fixture_strategy_profiles`, validated by `shipper_test_fixture_profile_has_required_controls` and `shipper_test_fixture_profile_is_privacy_safe`, surfaced by `shipper_test_fixture_strategy_rows`, and verified by `scripts/shippers-test-fixture-strategy-check.ps1`.

Each `ShipperTestFixtureProfile` records `fixture_key`, `shipper_state`, `fixture_scenario`, `local_test_use`, `automated_test_use`, `synthetic_fields`, `forbidden_real_data`, `refresh_process`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_test_fixture_realistic_non_demo` | Create realistic non-demo fixtures for local and automated tests. | `shipper_test_fixture_non_demo_missing` | `shipper_test_fixture_non_demo_reviewed` |
| `shipper_test_fixture_coverage_matrix` | Cover active, blocked, onboarding, needs-review, customer-linked, third-party, warehouse, manufacturer, appointment-required, restricted-access, hazmat, and missing-setup shippers. | `shipper_test_fixture_coverage_missing` | `shipper_test_fixture_coverage_reviewed` |
| `shipper_test_fixture_sensitive_data_safety` | Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data. | `shipper_test_fixture_real_data_detected` | `shipper_test_fixture_sensitive_data_reviewed` |
| `shipper_test_fixture_local_automated_tests` | Use fixtures for local and automated tests. | `shipper_test_fixture_coverage_missing` | `shipper_test_fixture_test_use_reviewed` |
| `shipper_test_fixture_refresh_process` | Document fixture refresh process. | `shipper_test_fixture_refresh_process_missing` | `shipper_test_fixture_refresh_process_recorded` |
| `shipper_test_fixture_route_impact` | Document route impact for every fixture profile. | `shipper_test_fixture_route_impact_missing` | `shipper_test_fixture_route_impact_documented` |

## Fixture Matrix

| Fixture scenario | State | Local and automated tests | Synthetic data rule |
| --- | --- | --- | --- |
| `active` | active | Directory, inspector, performance, load history, and open loads. | realistic non-demo fixtures with synthetic customer, contact, and pickup location values. |
| `blocked` | blocked | Block banner, restore eligibility, and release blockers. | no real customer, real carrier, real contact, real credential, or restricted instruction data. |
| `onboarding` | onboarding | Setup progress, contacts, pickup locations, and documents. | production-shaped synthetic onboarding owner and document labels. |
| `needs-review` | needs-review | Review queue, data quality, tasks, and review completion. | synthetic review reasons and task titles only. |
| `customer-linked` | active | Linked customers, duplicate candidates, and merge review. | synthetic customer references and duplicate groups only. |
| `third-party` | active | Third-party ownership, carrier-facing reads, and safe contacts. | synthetic carrier and customer aliases only. |
| `warehouse` | active | Warehouse pickup locations, geofences, access rules, and document requirements. | synthetic facility, geofence, and pickup location fields only. |
| `manufacturer` | active | Manufacturer commodities, packaging, documents, and load defaults. | synthetic commodity and packaging rules only. |
| `appointment-required` | active | Appointment rules, pickup rules, check-ins, and missed pickups. | synthetic appointment windows and check-in states only. |
| `restricted-access` | active | Restricted access, redaction, denied reads, and safe support evidence. | no restricted instruction data; use synthetic access labels only. |
| `hazmat` | active | Hazmat commodity, document requirements, risk flags, and compliance review. | synthetic hazmat classes and risk flags only. |
| `missing-setup` | needs-review | Missing setup, data quality, tasks, and import validation gaps. | synthetic missing setup flags and validation errors only. |

## Fixture Refresh Process

The fixture refresh process runs before fixture rollout and whenever Shipper route contracts, data dictionaries, privacy controls, or import/export behavior changes. Refresh review must rotate synthetic names, scan for real customer, real carrier, real contact, real credential, and restricted instruction data, compare fixture fields against current route impact, and update local and automated tests together.

## Route Inventory

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-test-fixture-strategy-check.ps1` to verify source contract, fixture strategy documentation, route inventory, realistic non-demo fixture matrix, privacy-safe synthetic fields, local and automated tests, and fixture refresh process remain aligned. A successful local gate prints `Shippers test fixture strategy contract passed.`
