# Load Boards export controls

Load Boards export controls define the safe export contract for board lists and diagnostics evidence. STLoads remains the load board of record, and this pass documents export behavior on existing route families.

This adds no backend route. It adds no browser route, mutation behavior, migration, IBM deployment route, build step, commit, git push, or deploy.

## Contract

Support CSV, Excel, and PDF exports with applied filters, generated timestamp, export actor, company, visible columns, redaction, and route/audit references.

Prevent restricted rates, contacts, customer details, provider payloads, and cross-company records from exporting.

The export request must preserve the operator-visible filter contract. The export result must include only records the actor can view in the current company and only columns the actor can see in the UI.

## Route coverage

Exports use existing Load Boards route families:

- `GET /api/loadboard/loads/export`
- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/handoffs/:id`

CSV export, Excel export, and PDF export must all include applied filters, generated timestamp, export actor, company, visible columns, route references, and audit references. Excel and PDF formats follow the same redaction contract as CSV and must not add hidden columns.

## Redaction and permissions

Restricted fields include rates, margin-like financial values, contact names, phone numbers, email addresses, customer restricted instructions, provider payloads, provider private messages, diagnostics internals, credentials, tokens, cookies, sessions, authorization headers, and cross-company records.

Permissions are checked before export preview, before export generation, and before diagnostics export. Empty exports return a valid file with headers, filter summaries, generated timestamp, export actor, company, and route/audit references.

Filter summaries must include safe labels for board, status, lane, date range, customer visibility profile, provider, stale state, reconciliation state, and selected columns without exposing restricted search criteria.

## Test coverage

Tests cover CSV export, Excel export, PDF export, filter summaries, redaction, permissions, empty exports, and export audit.

## Audit

Export audit events include:

- `loadboard_export_requested`
- `loadboard_export_redacted`
- `loadboard_export_denied`
- `loadboard_export_completed`

Audit evidence includes actor, company, export format, route family, filters, visible columns, row count, selected row count when applicable, redaction state, route/audit references, timestamp, and correlation id.
