# Loads Reconciliation Jobs

Loads reconciliation verifies that derived workflow state still matches the source records that own it.

Routes:

- `POST /api/loadboard/loads/reconciliation/run`
- `GET /api/loadboard/loads/reconciliation/failures`

Scopes:

- `stloads`: compares Saber load workflow state with the latest local STLoads handoff or webhook event.
- `accounting`: compares delivered, completed, or closed load readiness with invoice state.
- `documents`: compares dispatch, delivery, billing, and close readiness with actual received load documents.

Run request:

```json
{
  "load_id": "optional-load-uuid",
  "scopes": ["stloads", "accounting", "documents"],
  "retry_failed": true
}
```

Run behavior:

- Defaults to all scopes when scopes are omitted or invalid.
- Limits each run to the newest 250 non-archived loads for the company unless a specific `load_id` is supplied.
- Writes `load_reconciliation_failed` events for detected mismatches.
- Writes `load_reconciliation_retry_scheduled` events when `retry_failed` is true and a failure is retryable.
- Keeps reconciliation evidence in `load_events` so the load audit timeline remains the operational source of record.

Failure listing:

`GET /api/loadboard/loads/reconciliation/failures` returns recent company-scoped reconciliation failures from `load_events`.

Supported query parameters:

- `load_id`
- `scope`
- `limit`

Access:

- Both routes require authentication.
- Run requires `x-sabertms-csrf: loads.v1`.
- Both routes require `loads.admin` or compatible admin permission.
- Run uses the Loads bulk rate-limit bucket.
- Failure listing uses the Loads read rate-limit bucket.
