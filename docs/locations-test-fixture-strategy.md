# Location Test Fixture Strategy

## Scope

`docs/locations-test-fixture-strategy.md` defines the Locations test fixture strategy. Create realistic non-demo fixtures for local and automated tests. Cover shipper, receiver, yard, terminal, port, rail ramp, warehouse, shop, blocked, missing geocode, geofence-enabled, and appointment-required locations. Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data. Document fixture refresh process.

The fixture strategy contract is represented in the backend by `LocationTestFixtureStrategyPolicy` and `LocationTestFixtureProfile`, checked by `location_test_fixture_strategy_policies`, returned by `location_test_fixture_strategy_profiles`, validated by `location_test_fixture_profile_has_required_controls` and `location_test_fixture_profile_is_privacy_safe`, surfaced by `location_test_fixture_strategy_rows`, and verified by `scripts/locations-test-fixture-strategy-check.ps1`.

Each `LocationTestFixtureProfile` records `fixture_key`, `location_state`, `fixture_scenario`, `local_test_use`, `automated_test_use`, `synthetic_fields`, `forbidden_real_data`, `refresh_process`, and `route_impact`. This task adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, or push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `location_test_fixture_realistic_non_demo` | Create realistic non-demo fixtures for local and automated tests. | `location_test_fixture_non_demo_missing` | `location_test_fixture_non_demo_reviewed` |
| `location_test_fixture_coverage_matrix` | Cover shipper, receiver, yard, terminal, port, rail ramp, warehouse, shop, blocked, missing geocode, geofence-enabled, and appointment-required locations. | `location_test_fixture_coverage_missing` | `location_test_fixture_coverage_reviewed` |
| `location_test_fixture_sensitive_data_safety` | Ensure fixtures never use real customer, carrier, contact, credential, or restricted instruction data. | `location_test_fixture_real_data_detected` | `location_test_fixture_sensitive_data_reviewed` |
| `location_test_fixture_local_automated_tests` | Use fixtures for local and automated tests. | `location_test_fixture_coverage_missing` | `location_test_fixture_test_use_reviewed` |
| `location_test_fixture_refresh_process` | Document fixture refresh process. | `location_test_fixture_refresh_process_missing` | `location_test_fixture_refresh_process_recorded` |
| `location_test_fixture_route_impact` | Document route impact for every Location fixture profile. | `location_test_fixture_route_impact_missing` | `location_test_fixture_route_impact_documented` |

## Fixture Matrix

| Fixture scenario | State | Local and automated tests | Synthetic data rule |
| --- | --- | --- | --- |
| `shipper` | active | Directory filters, inspector profile, linked customers, load history, and open loads. | realistic non-demo fixtures with synthetic shipper facility, customer alias, contact, address, hours, and route values. |
| `receiver` | active | Receiver directory search, appointment windows, contacts, documents, and export redaction. | realistic non-demo fixtures with synthetic receiver facility, appointment contact, document label, and address. |
| `yard` | active | Yard access rules, geofence reads, check-in labels, and restricted redaction. | no real customer, real carrier, real contact, real credential, or restricted instruction data. |
| `terminal` | active | Terminal profile, carrier links, calendar exceptions, and access rules. | realistic non-demo fixtures with synthetic terminal code, carrier alias, calendar exception, and access label. |
| `port` | active | Port timezone, geocode, documents, and appointment rules. | realistic non-demo fixtures with synthetic port terminal name, timezone evidence, document labels, and coordinates. |
| `rail ramp` | active | Rail ramp access, carrier links, open loads, and risk flags. | realistic non-demo fixtures with synthetic rail ramp name, carrier alias, risk flag, and access note. |
| `warehouse` | active | Warehouse hours, appointment rules, documents, contacts, and load history. | realistic non-demo fixtures with synthetic warehouse name, contacts, dock labels, hours, and document references. |
| `shop` | active | Shop profile, contacts, calendar exceptions, tasks, and data quality. | realistic non-demo fixtures with synthetic shop name, service contact, task title, and calendar exception. |
| `blocked` | blocked | Blocked banner, restore eligibility, task creation, and route denial evidence. | realistic non-demo fixtures with synthetic blocked reason, reviewer, task title, and audit label. |
| `missing geocode` | needs-review | Missing geocode review, address correction, duplicate candidates, and data quality. | realistic non-demo fixtures with synthetic address, missing geocode flag, duplicate hint, and review reason. |
| `geofence-enabled` | active | Geofence map state, confidence, restricted redaction, and yard events. | realistic non-demo fixtures with synthetic coordinates, radius, confidence, and geofence source. |
| `appointment-required` | active | Appointment requirements, hours, calendar conflicts, and contact routing. | realistic non-demo fixtures with synthetic appointment window, dock label, scheduling contact, and lead time. |

## Fixture Refresh Process

The fixture refresh process runs before fixture rollout and whenever Location route contracts, data dictionaries, privacy controls, geocode behavior, geofence behavior, or import/export behavior changes. Refresh review must rotate synthetic names, scan for real customer, real carrier, real contact, real credential, and restricted instruction data, compare fixture fields against current route impact, rerun synthetic geocode/geofence evidence, and update local and automated tests together.

## Route Inventory

Browser routes remain `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Full Location API inventory: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/locations-test-fixture-strategy-check.ps1` to verify source contract, fixture strategy documentation, route inventory, realistic non-demo fixture matrix, privacy-safe synthetic fields, local and automated tests, and fixture refresh process remain aligned. A successful local gate prints `Locations test fixture strategy contract passed.`
