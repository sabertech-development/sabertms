# Load Boards emergency stop

The emergency stop pauses outbound Load Boards mutations while keeping Saber TMS available for sign-in, reads, exports, dashboards, tasks, and other non-STLoads work.

Emergency stop supports company-scoped and system-scoped controls to pause all board posting, retry automation, refresh automation, webhook-driven mutation, and bulk posting. Operators must see when posting automation is paused and why, without exposing restricted configuration details.

Control:

- `LOADBOARDS_STLOADS_EMERGENCY_STOP`
- Enabled values: `1`, `true`, `enabled`, `on`, `yes`
- Disabled values: unset, blank, `false`, `0`, or any other value

Backend contract:

- `LoadBoardEmergencyStopDecision`
- `load_board_emergency_stop_decision(`
- `load_board_emergency_stop_guard(`
- `load_board_stloads_emergency_stop_enabled(`
- `loadboards_emergency_stop_enabled`
- `Load board outbound actions are paused.`

Blocked routes while enabled:

- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/loadboard/stloads/errors/:id/resolve`
- `POST /api/loadboard/stloads/errors/:id/dismiss`
- `POST /api/loadboard/loads/bulk` mutation operations

Blocked requests return `423 Locked` with error code `loadboards_emergency_stop_enabled` and the plain-English message `Load board outbound actions are paused.` The guard runs before handoff, retry, resolve, dismiss, or bulk mutation events are written, so no new outbound STLoads work is queued while the stop is enabled. Bulk export remains available because it does not create outbound STLoads work.

Partial pause states must suppress only the configured automation class while preserving manual safe actions that do not mutate STLoads. Required coverage includes emergency stop enable, disable, partial pause, automation suppression, manual safe actions, permissions, observability, and audit events.

Read-only Load Boards routes remain available. STLoads remains the load board of record.

## Status Banner

The existing `GET /api/loadboard/stloads/health` response exposes:

- `emergency_stop_enabled`
- `emergency_stop_message`

The `/load-boards` browser route reads that health response with `StloadsOperationalHealthResponse` and `load_board_emergency_stop_banner(`. When `emergency_stop_enabled` is true, the page renders `loadboards-emergency-stop-banner` with the label `Outbound actions paused` and the message `Load board outbound actions are paused.`

The banner is informational and operator-facing. It does not create, publish, withdraw, close, requeue, retry, resolve, dismiss, or mutate STLoads records.

## Admin Audit

Admin-only audit route:

- `GET /api/loadboard/stloads/emergency-stop/audit`

Backend contract:

- `get_stloads_emergency_stop_audit`
- `LoadBoardEmergencyStopAuditEntry`
- `LoadBoardEmergencyStopAuditResponse`
- `load_board_emergency_stop_audit_entry(`
- `load_board_emergency_stop_audit_payload(`
- `loadboards_emergency_stop_audit`
- `Current emergency stop state reviewed`
- `permission: LOADS_ADMIN`
- `legacy_permissions: &["search.admin"]`

Each audit entry records actor, reason, enabled state, disabled state, timestamp, and correlation id. The route writes sanitized `search_audit_log` evidence and returns the current emergency-stop audit entry to admins only.

This adds no backend route beyond the already documented health and audit surface.
