# Load Boards Outage Recovery

Document: `docs/loadboards-outage-recovery.md`

Load Boards outage recovery defines the operator-safe recovery sequence after STLoads returns. This adds no backend route.

## Route Surface

- `GET /api/loadboard/stloads/health`
- `GET /api/loadboard/loads`
- `GET /api/loadboard/stloads/events`
- `GET /api/loadboard/stloads/errors`
- `POST /api/loadboard/stloads/requeue`
- `POST /api/loadboard/stloads/errors/:id/retry`
- `POST /api/dashboard/actions/create-task`

## Recovery Sequence

1. Recheck STLoads credentials through `GET /api/loadboard/stloads/health`.
2. Drain queued local actions through existing STLoads queue routes.
3. Retry safe failures through `POST /api/loadboard/stloads/errors/:id/retry`.
4. Mark unsafe failures for review through `POST /api/dashboard/actions/create-task`.
5. Record recovery audit events before marking recovery complete.

## Audit Events

- `loadboard_outage_recovery_started`
- `loadboard_outage_credentials_rechecked`
- `loadboard_outage_queue_drained`
- `loadboard_outage_safe_retry_requested`
- `loadboard_outage_unsafe_failure_marked_for_review`
- `loadboard_outage_recovery_completed`

Unsafe failures include failed close, failed withdraw, mismatched provider state, and any state that cannot be confirmed against STLoads after recovery. Those records must not be retried automatically.

STLoads remains the load board of record.
