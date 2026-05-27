# Load Boards support diagnostics

Support diagnostics define a single-record evidence bundle for a Load Boards handoff. The bundle lets support review one board record without exposing raw provider payloads, credentials, tokens, or private notes.

STLoads remains the load board of record. The diagnostics bundle reads local Saber TMS evidence only and does not create, publish, withdraw, close, requeue, book, chat, export, or mutate STLoads records.

## Contract

Backend contract:

- `LoadBoardSupportDiagnosticsBundle`
- `LoadBoardSupportDiagnosticsTimestamps`
- `LoadBoardSupportDiagnosticsRetryEntry`
- `load_board_support_diagnostics_bundle(`
- `load_board_support_diagnostics_correlation_ids(`

Required bundle fields:

- handoff id
- provider record id
- correlation ids
- timestamps
- retry trail
- redacted request metadata
- redacted response metadata
- current state

## Data sources

This adds no backend route. The bundle is assembled from existing company-scoped Load Boards evidence:

- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/loads/reconciliation/failures`

The support bundle uses the handoff detail summary for load id, handoff id, provider record id, and current state. It uses the handoff timeline for timestamps, the retry history for retry trail, and sanitized metadata for request and response details.

## Redaction

The bundle must redact sensitive keys and values before support review. Redacted request metadata and redacted response metadata must remove or mask credentials, tokens, sessions, cookies, authorization headers, contact details, restricted financial values, and private notes.

Raw STLoads payloads are not part of the support bundle. If raw payload access is ever needed, it must use a separate restricted route, permission gate, audit log, expiration, and approval flow.

## Route impact

The single-record support diagnostics bundle uses existing read routes and adds a restricted export route for admin-only support review:

- `GET /api/loadboard/stloads/handoffs/:id/diagnostics/export`

Backend export contract:

- `LoadBoardSupportDiagnosticsExportResponse`
- `load_board_support_diagnostics_export_response(`
- `export_stloads_support_diagnostics`
- `loadboards_support_diagnostics_export`
- `permission: LOADS_ADMIN`
- `legacy_permissions: &["search.admin"]`

The export route is admin-only. It requires authentication, company scope, permission checks, export rate limiting, redaction, audit logging, and expiration. Exports expire after 24 hours and are intended for short-lived support review, not long-term evidence storage.

The export response contains the same redacted diagnostics bundle plus an export id, expiration timestamp, and route. It must not expose raw provider payloads, credentials, tokens, sessions, cookies, authorization headers, contact details, restricted financial values, or private notes.
