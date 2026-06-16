# Load Boards Provider Reconciliation

Document: `docs/loadboards-provider-reconciliation.md`

Compare local posting state against STLoads state and flag mismatches, missing provider records, stale local records, missing webhook events, and provider-side changes.

This adds no backend route. Provider reconciliation uses existing Load Boards read, event, error, task, handoff, and lifecycle routes.

## Route Surface

- `GET /api/loadboard/stloads/handoffs`
- `GET /api/loadboard/stloads/handoffs/:id`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `POST /api/dashboard/actions/create-task`
- `POST /api/loadboard/stloads/withdraw?load_id={load_id}`
- `POST /api/loadboard/stloads/close?load_id={load_id}`

## Actions

Safe reconciliation actions such as refresh, mark stale, request review, withdraw local, close local, or manager correction where permitted must preserve local audit evidence and avoid overwriting STLoads facts. safe reconciliation actions such as refresh, mark stale, request review, withdraw local, close local, or manager correction where permitted are operator-reviewed before any existing lifecycle route is used.

Coverage must include matching state, mismatched state, missing provider record, missing local record, safe correction, permissions, observability, and audit events.

Audit events are `loadboard_provider_reconciliation_checked`, `loadboard_provider_reconciliation_action_requested`, and `loadboard_provider_reconciliation_blocked`.

STLoads remains the load board of record.
