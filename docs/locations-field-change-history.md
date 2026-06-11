# Locations Field Change History

Location field-level change history is stored through route-owned `search_audit_log` audit evidence and surfaced as `field_change_history` in the Location detail envelope. Each history row stores `field_name`, previous value, new value, actor, timestamp, route, operation, reason, `value_redacted`, `correlation_id`, and `idempotency_key`. This document adds no backend route, IBM deployment route, external publication route, build step, commit, git push, or STLoads mutation path.

## Storage

- Profile updates store changed fields through `PATCH /api/locations/:id` audit evidence.
- Address correction, geocode, timezone, lifecycle, duplicate review, merge, customer links, carrier links, document links, contacts, hours, calendars, appointment rules, access rules, geofence, instructions, and restricted instructions store route-owned field deltas when their mutation emits a `changes` audit map.
- `fetch_location_field_change_history` expands `search_audit_log.filters.changes` into bounded, newest-first history rows for `GET /api/locations/:id`.
- Stable read failure error: `location_change_history_query_failed`.

## Redaction

- Redact sensitive previous and new values when permission is missing.
- Sensitive fields include restricted instructions, gate codes, security instructions, restricted routing notes, sensitive facility instructions, appointment credentials, precise coordinates, contact email, contact phone, internal dispatch instructions, and driver-facing instructions.
- Redacted rows return `value_redacted: true`; inspector values render as `Restricted`.
- Non-redacted empty values render as `Empty`.

## Inspector

Show change history in the location inspector as `Change History`. The section renders recent field-level Location change history rows with field label, previous-to-new value summary, actor, timestamp, route, and reason. If no rows are available, show `No field-level location change history`; do not invent placeholder rows.

## Route Coverage

Field change history evidence covers browser routes `/locations`, `/locations/:location_id`, and `/locations?selected_id={location_id}`.

Field change history evidence covers API routes `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.

## Local Gate

Run `scripts/locations-field-change-history-check.ps1` before Location production signoff. The gate validates this document, `apiroutes.md`, backend `LocationFieldChangeHistoryRecord`, frontend inspector rendering, and redaction behavior.
