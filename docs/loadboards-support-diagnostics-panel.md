# Load Boards support diagnostics panel

The support diagnostics panel is a restricted support view for provider-facing evidence. STLoads remains the load board of record, and the panel reads existing Load Boards evidence without exposing raw provider payloads or operator-only restricted data.

This adds no backend route. It adds no browser route, mutation behavior, migration, IBM deployment route, build step, commit, git push, or deploy.

## Contract

Add a permissioned diagnostics panel with provider IDs, correlation IDs, webhook history, retry history, last sync, last provider error, idempotency keys, and reconciliation status.

Keep diagnostics hidden from normal operators and redact payloads, contacts, rates, and restricted customer data.

The diagnostics panel requires `loadboard.diagnostics.view` or an approved support/admin role. Operators without that permission must not see diagnostics navigation, panel content, export actions, raw route labels, provider payloads, or copied correlation internals.

## Route coverage

The panel uses existing company-scoped Load Boards evidence:

- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/loads/reconciliation/failures`

Missing diagnostics must render a stable empty state instead of a blank panel. Provider outage diagnostics must show outage state, impacted provider, last successful sync, last provider error, retry state, reconciliation status, and the safe support action without exposing restricted payloads.

## Redaction

Diagnostics redact request payloads, response payloads, contacts, rates, restricted customer data, credentials, tokens, cookies, sessions, authorization headers, customer private instructions, exact restricted financial values, and raw provider notes.

Allowed support fields include provider record IDs, correlation IDs, webhook event IDs, retry attempt timestamps, idempotency keys, reconciliation status, last sync, last provider error class, and safe route references.

## Test coverage

Tests cover diagnostics visibility, redaction, route access, missing diagnostics, provider outage diagnostics, and audit access logging.

Permission-denied route access must return a stable forbidden state and must not leak whether a cross-company provider record exists. Diagnostics visibility must be company-scoped and permission-scoped.

## Audit

Diagnostics reads and exports are audited with:

- `loadboard_support_diagnostics_viewed`
- `loadboard_support_diagnostics_redacted`
- `loadboard_support_diagnostics_denied`

Audit evidence includes actor, company, handoff id, load id when available, provider record id when available, route family, redaction state, support role, timestamp, and correlation id.
