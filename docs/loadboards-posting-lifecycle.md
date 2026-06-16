# Load Boards posting lifecycle

Documentation path: `docs/loadboards-posting-lifecycle.md`.

Load Boards posting lifecycle is the operator and provider state contract for STLoads posting. It supports draft, queued, posted, refreshed, booked, failed, withdrawn, expired, closed, and canceled states with validated transitions before the browser applies optimistic UI state or the backend accepts a mutation.

Validated transitions:

- draft + queue -> queued through `POST /api/loadboard/stloads/push?load_id={load_id}`.
- queued + provider_posted -> posted through `POST /api/loadboard/stloads/webhooks/status`.
- posted + refresh -> refreshed through `GET /api/loadboard/loads?selected_id={load_id}&limit=1`.
- refreshed + provider_posted -> posted through `POST /api/loadboard/stloads/webhooks/status`.
- posted + provider_booked -> booked through `POST /api/loadboard/stloads/webhooks/status`.
- queued + provider_failed -> failed through `POST /api/loadboard/stloads/webhooks/status`.
- queued or posted + withdraw -> withdrawn through `POST /api/loadboard/stloads/withdraw?load_id={load_id}`.
- queued + expire -> expired through `POST /api/loadboard/stloads/webhooks/status`.
- posted + close -> closed through `POST /api/loadboard/stloads/close?load_id={load_id}`.
- queued + cancel -> canceled through `POST /api/loadboard/stloads/webhooks/status`.
- failed, withdrawn, expired, or canceled + retry -> queued through `POST /api/loadboard/stloads/requeue?load_id={load_id}`.

Every mutation records actor, company, source load, provider record, reason, timestamp, idempotency key, and audit event. Audit events include `loadboard_posting_lifecycle_queued`, `loadboard_posting_lifecycle_posted`, `loadboard_posting_lifecycle_refreshed`, `loadboard_posting_lifecycle_booked`, `loadboard_posting_lifecycle_failed`, `loadboard_posting_lifecycle_withdrawn`, `loadboard_posting_lifecycle_expired`, `loadboard_posting_lifecycle_closed`, `loadboard_posting_lifecycle_canceled`, and `loadboard_posting_lifecycle_retried`.

The lifecycle contract blocks invalid transition, stale state, provider failure, missing permissions, and unsafe retry behavior before mutation. Tests cover lifecycle transitions, invalid transitions, stale state, provider failure, retry behavior, permissions, and audit logging.

STLoads remains the load board of record. This adds no new backend route, IBM deployment route, build step, commit, git push, or deploy.
