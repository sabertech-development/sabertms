# Loads Acceptance Criteria

Loads acceptance criteria define the minimum production behavior required for the Loads tab. A release is blocked when a required workflow, backend route, UI state, test, route note, business signoff, or dispatcher signoff is missing.

## V1 Production Workflows

The Loads tab is production ready only when these v1 production workflows are complete and verified without demo data or placeholder behavior:

- load list: operators can view company-scoped loads with stable sorting, filtering, pagination, permission-filtered columns, and visible refresh behavior.
- load detail: operators can inspect a selected load, schedule, customer, carrier, route, tracking, documents, accounting readiness, and STLoads state without leaving the table context.
- create load: authorized users can create a load with required fields, company scope, audit logging, and safe validation failures.
- status update: authorized users can move a load through allowed lifecycle states while blocked transitions return machine-readable errors.
- bulk action: authorized users can run bulk updates only against selected company-scoped loads and receive partial-result counts.
- csv export: authorized users can export only allowed fields, active filters, bounded rows, and audited export activity.
- import validation: authorized users can validate imported load rows before creation and receive row-level errors without creating failed rows.
- tracking event: authorized users can add or ingest tracking events with source, event time, location, and audit coverage.
- document workflow: authorized users can upload, update, remove, and inspect load-owned document metadata while required-document blockers stay visible.
- STLoads push: authorized users can push eligible loads to STLoads with local audit state before external handoff.

## Backend Routes And Tests

Every required Loads route must have route-level tests for auth, company scope, permissions, validation, safe errors, and audit behavior when the route mutates or exports data.

Required route coverage:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/:id`
- `GET /api/loadboard/loads/:id/events`
- `GET /api/loadboard/loads/:id/documents`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/loads`
- `PATCH /api/loadboard/loads/:id/status`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/loads/import/validate`
- `POST /api/loadboard/loads/:id/tracking/events`
- `POST /api/loadboard/loads/:id/alerts/:alert_kind/acknowledgements`
- `POST /api/loadboard/loads/:id/documents`
- `PATCH /api/loadboard/loads/:id/documents/:document_id`
- `DELETE /api/loadboard/loads/:id/documents/:document_id`
- `GET /api/loadboard/search`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/webhooks/status`

Route tests must prove:

- unauthenticated requests fail before data access.
- company scope cannot be bypassed by null or mismatched company identifiers.
- read permissions and mutation permissions are distinct.
- CSRF is required for browser-origin state-changing Loads requests.
- validation failures are machine-readable and do not create partial side effects.
- audit events record actor, company, route, operation, target load, result, and correlation id.
- STLoads failures do not corrupt Saber-owned load data.

## UI States

The Loads UI must expose these UI states for every primary workflow:

- loading state: shows stable dimensions without layout shift and without fake records.
- empty state: shows no-record state only after a real successful company-scoped response.
- loaded state: shows real API data with permission-filtered actions and no placeholder rows.
- error state: shows retryable route or provider failure without clearing already loaded safe data.
- permission-denied state: hides restricted actions and explains unavailable controls without revealing restricted fields.
- stale state: identifies stale table, tracking, document, or STLoads sections when a refresh or provider call cannot verify current state.

The table, inspector, command controls, drawers, filters, export control, import validation, document controls, and STLoads actions must keep text within bounds on desktop and tablet viewports.

## Signoff

Business signoff and dispatcher signoff are required before production release.

Business signoff must confirm:

- required v1 production workflows match the operating process.
- required fields and blockers reflect Saber TMS policy.
- export, import, document, tracking, and STLoads behavior are acceptable for production use.

Dispatcher signoff must confirm:

- the load list, load detail, status update, document workflow, tracking event workflow, bulk action workflow, and STLoads push workflow can be completed during active dispatch work.
- the UI states are clear under loading, empty, loaded, error, permission-denied, and stale conditions.
- no workflow depends on demo data, placeholder copy, or hidden local-only state.

## Release Gate

The Loads tab is a release blocker when acceptance evidence is missing for a required workflow, backend route and tests, UI state, business signoff, dispatcher signoff, or `apiroutes.md` route ledger entry.
