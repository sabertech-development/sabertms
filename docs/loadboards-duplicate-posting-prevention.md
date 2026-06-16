# Load Boards duplicate posting prevention

Documentation path: `docs/loadboards-duplicate-posting-prevention.md`.

Load Boards duplicate posting prevention blocks repeated active postings for the same load, lane, customer rule, provider state, and visibility profile unless the operator is using an explicitly permitted repost path. The duplicate key is built from normalized load identity, lane, customer posting rule, active provider-state bucket, and visibility profile so punctuation or casing differences do not bypass the check.

Duplicate detection runs before create, retry, refresh, and bulk posting. Browser bulk review uses the same composite key before queueing selected loads, while backend STLoads handoff routes remain authoritative before any local handoff event is written.

Covered routes:

- `POST /api/loadboard/stloads/push?load_id={load_id}`
- `POST /api/loadboard/stloads/queue?load_id={load_id}`
- `POST /api/loadboard/stloads/requeue?load_id={load_id}`
- `GET /api/loadboard/loads?selected_id={load_id}&limit=1`

Allowed exceptions:

- `approved_repost=true` with a non-empty `repost_approval_id`.
- Explicit requeue through `POST /api/loadboard/stloads/requeue?load_id={load_id}` when the lifecycle state permits retry.
- Idempotent replay under the same `idempotency-key`, recorded without creating a second posting.

Audit events:

- `loadboard_duplicate_posting_checked`
- `loadboard_duplicate_posting_blocked`
- `loadboard_duplicate_posting_allowed_repost`
- `loadboard_duplicate_posting_idempotency_replay`

Blocked duplicates return stable duplicate-posting copy before create, retry, refresh, or bulk posting proceeds. Approved reposts, allowed retries, and idempotency replays preserve route-owned audit evidence with actor, company, source load, duplicate key, reason, timestamp, `idempotency-key`, provider record when present, and audit event.

STLoads remains the load board of record. This adds no new backend route, browser route, database migration, IBM deployment route, build step, commit, git push, or deploy.
