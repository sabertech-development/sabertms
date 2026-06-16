# Load Boards Provider Outage Mode

Document: `docs/loadboards-provider-outage-mode.md`

Load Boards provider outage mode defines how `/load-boards` behaves when STLoads is unavailable. This adds no backend route.

Provider outage mode applies when STLoads is down, delayed, partially unavailable, rate-limited, or returning inconsistent webhook data. It must show degraded-state messaging instead of a blank page. Disable unsafe actions while preserving read-only visibility, local audit evidence, and safe retry guidance.

## Route Surface

- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/loads/export`
- `POST /api/loadboard/stloads/push`
- `POST /api/loadboard/stloads/requeue`
- `POST /api/loadboard/stloads/withdraw`
- `POST /api/loadboard/stloads/close`
- `POST /api/loadboard/stloads/errors/:id/retry`

## Outage Rule

When `GET /api/loadboard/stloads/health` or STLoads event reads indicate provider outage, the browser enters Provider outage mode.

Visible copy: `STLoads is unavailable. Saber TMS is read-only except safe local queues.`

Audit event: `loadboard_provider_outage_mode_applied`

Coverage must include outage detection, degraded UI, disabled actions, safe retries, recovery behavior, observability, and no blank screen.

## Action Behavior

| Surface or action | Behavior | Operator label |
| --- | --- | --- |
| Push to STLoads | queued | Queue locally |
| Requeue | queued | Queue locally |
| Webhook retry | queued | Queue locally |
| Withdraw | blocked | Blocked until STLoads returns |
| Close | blocked | Blocked until STLoads returns |
| Load board rows | read-only | Read-only |
| Inspector | read-only | Read-only |
| Export | read-only | Read-only |
| STLoads record links | hidden | Hidden until STLoads returns |

Safe local queues may write only local Saber TMS queue records and must preserve idempotency keys and audit context. Unsafe provider actions, including withdraw and close, remain blocked because STLoads state cannot be confirmed during an outage.

STLoads remains the load board of record.
