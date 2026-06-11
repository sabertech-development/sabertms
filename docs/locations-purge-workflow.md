# Locations Purge Workflow

Location purge workflow is documented in `docs/locations-purge-workflow.md`, checked by `scripts/locations-purge-workflow-check.ps1`, and mirrored in backend `LocationPurgeWorkflowStep` entries returned from `location_purge_workflow_steps`. It defines the governed destructive cleanup path for Location records after retention has expired. It requires admin permission and retention eligibility, previews affected records before purge, blocks purge when legal hold or active operational references exist, and audits purge decisions. This document adds no backend route, browser route, API route, migration, IBM deployment, build step, commit, push, or STLoads mutation path.

Require admin permission and retention eligibility. Preview affected records before purge. Block purge when legal hold or active operational references exist. Audit purge decisions.

Workflow field keys are `step_key`, `required_permission`, `required_evidence`, `blocked_when`, `stable_error`, and `audit_operation`.

## Workflow Gates

| Step key | Required permission | Required evidence | Blocked when | Stable error | Audit operation |
| --- | --- | --- | --- | --- | --- |
| admin_permission_gate | `locations.admin` | authenticated company-scoped admin session, purge reason, CSRF token, idempotency key, and correlation id | actor lacks `locations.admin` or `search.admin`, or company scope is missing | `location_purge_permission_denied` | `location_purge_denied` |
| retention_eligibility_check | `locations.admin` | expired `location_data_retention_policies` classification, archived or inactive lifecycle, no retained geofence, document, link, note, contact, hours, calendar, appointment, access, or audit dependency | retention period is not satisfied or required retention classification is missing | `location_purge_retention_not_eligible` | `location_purge_eligibility_checked` |
| affected_records_preview | `locations.admin` | preview counts for profile, contacts, hours, calendars, appointment rules, access rules, geofence events, documents, customer links, carrier links, load links, tasks, duplicate reviews, merge records, notes, restricted instructions, imports, exports, block/archive/restore records, and audit | preview is stale, missing, unacknowledged, or no longer matches the location purge candidate | `location_purge_preview_required` | `location_purge_previewed` |
| legal_hold_block | `locations.admin` | legal hold, regulatory hold, audit hold, customer dispute hold, carrier dispute hold, billing hold, safety hold, access hold, geofence hold, document hold, and litigation hold check | any legal hold, regulatory retention hold, audit hold, document hold, or dispute hold is active | `location_purge_legal_hold_active` | `location_purge_blocked` |
| active_operational_reference_block | `locations.admin` | open loads, active tenders, appointments, geofence events, open tasks, documents, linked customers, linked carriers, active access rules, duplicate reviews, merge dependencies, claims, disputes, and STLoads reconciliation check | active operational references exist | `location_purge_active_reference_exists` | `location_purge_blocked` |
| purge_confirmation | `locations.admin` | `confirm=true`, approved preview id, final reason, retention decision, legal hold clear result, active reference clear result, redaction plan, and final approver | confirmation, reason, preview acknowledgement, retention eligibility, legal hold result, active-reference result, or final approver evidence is missing | `location_purge_confirmation_required` | `location_purge_confirmed` |
| audit_decision | `locations.admin` | actor, company, location id, affected record counts, before purge state, after purge state, reason, route, operation, idempotency key, correlation id, retention eligibility, legal hold state, active reference state, and redaction state | purge decision audit cannot be written | `location_purge_audit_failed` | `location_purge_decision` |

## Production Rules

- Require admin permission and retention eligibility before any purge attempt.
- Retention eligibility must use `location_data_retention_policies` and must fail closed when classification is missing.
- Preview affected records before purge and require the operator to acknowledge the current preview.
- Block purge when legal hold or active operational references exist.
- Active operational references include open loads, active tenders, appointments, geofence events, open tasks, document dependencies, linked customers, linked carriers, active access rules, duplicate reviews, merge dependencies, claims, disputes, and unresolved STLoads reconciliation.
- Audit purge decisions for denial, eligibility checks, previews, blockers, confirmations, successful purge decisions, and failed audit writes.
- Purge is destructive and must be executed only by a separately reviewed workflow or scheduled cleanup job after this contract is implemented by backend routes.

## Route Coverage

Location purge workflow evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Location purge workflow evidence covers all Location API routes: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-purge-workflow-check.ps1` before Location production signoff. The gate validates this document, `apiroutes.md`, backend `LocationPurgeWorkflowStep`, `location_purge_workflow_steps`, admin permission, retention eligibility, preview, legal-hold and active-reference blockers, stable errors, audit operations, `location_data_retention_policies`, and all Location API route coverage.

Locations purge workflow contract passed.
