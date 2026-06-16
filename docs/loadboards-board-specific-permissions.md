# Load Boards board-specific permissions

Board-specific permissions define the required action gates for the Load Boards production surface. STLoads remains the load board of record, and this pass documents permission enforcement on existing routes and UI surfaces.

This adds no backend route. It adds no browser route, migration, IBM deployment route, build step, commit, git push, or deploy.

## Contract

Separate permissions for view, post, retry, refresh, withdraw, close, approve, see rates, see diagnostics, export, correct mismatches, manage profiles, and use emergency stop.

Enforce permissions consistently across UI controls, routes, bulk actions, exports, diagnostics, webhooks, and analytics.

Required permission checks:

- `loadboard.view`
- `loadboard.post`
- `loadboard.retry`
- `loadboard.refresh`
- `loadboard.withdraw`
- `loadboard.close`
- `loadboard.approve`
- `loadboard.rates.view`
- `loadboard.diagnostics.view`
- `loadboard.export`
- `loadboard.mismatch.correct`
- `loadboard.profiles.manage`
- `loadboard.emergency_stop.use`

## Enforcement surfaces

The UI must hide actions when the actor lacks the matching permission and must render disabled states only when an operator needs to understand why an action is unavailable. Hidden actions and disabled actions must not be the only controls; every route must still deny unauthorized requests server-side.

Route enforcement uses the existing Load Boards route family:

- `GET /api/loadboard/loads`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`
- `POST /api/loadboard/loads/bulk`
- `POST /api/loadboard/stloads/webhooks/status`

Bulk actions must check each permission before action preview and again before execution. Webhooks must accept only provider-authorized calls and must not grant operator permissions by implication. Analytics must exclude restricted rows and restricted fields when the actor cannot see them.

## Test coverage

Tests cover each permission, hidden actions, denied routes, cross-company isolation, export redaction, and audit events. Cross-company isolation means an authorized operator from one company cannot view, mutate, export, diagnose, approve, correct, or profile-manage another company's board records.

Export redaction removes restricted rates, contact details, customer restricted instructions, provider payloads, private notes, and diagnostics internals when the actor lacks explicit permission. Rate columns are omitted or masked unless `loadboard.rates.view` is present.

## Audit

Every permission evaluation writes permission evidence for sensitive route families. Audit events include:

- `loadboard_permission_checked`
- `loadboard_permission_denied`
- `loadboard_permission_redacted`

Audit events must include actor, company, permission, action, route family, source load id when available, provider record id when available, decision, redaction state, timestamp, and correlation id.
