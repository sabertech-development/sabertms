# Dashboard Exception Root Cause

Dashboard exceptions now carry a normalized `root_cause` value. Automatic mapping classifies exception blockers as `carrier`, `customer`, `facility`, `document`, `edi`, `tracking`, `billing`, `internal_owner`, `integration`, `compliance`, or `unknown`; active manual corrections override the automatic value.

Manual corrections use `POST /api/dashboard/actions/root-cause`. The route is CSRF and idempotency protected, requires `search.admin`, accepts exception records only, validates the root-cause token, records a reason and audit reference, supersedes any previous active correction, writes an audit event, stores a Dashboard action outcome, and returns the refreshed exception row.

Changed API surface:
- `GET /api/dashboard`, `GET /api/dashboard/exceptions`, `GET /api/dashboard/records/:record_kind/:record_id`, refresh, and stream responses include `exceptions[].root_cause`.
- `GET /api/dashboard/export?section=exceptions` accepts `root_cause=` and emits a `root_cause` CSV column.
- `POST /api/dashboard/actions/root-cause` corrects the root cause with permission and audit controls.
- Alert rules accept `exception_root_cause` and route managers to `/dashboard?section=exceptions&root_cause=unknown`.
