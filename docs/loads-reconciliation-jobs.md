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

STLoads mismatch behavior:

- Compares Saber load board state from `loads.stloads_state` with the latest STLoads state from local handoff and webhook events.
- Normalizes equivalent STLoads states before comparison, including published/accepted to `posted`, carrier booked/booked/assigned to `covered`, completed to `closed`, removed to `withdrawn`, and sync failed/error/rejected to `failed`.
- Writes `stloads_state_mismatch` when Saber load board state differs from the latest STLoads state.
- Uses `/load-boards/stloads/{load_id}` as the operator route target for mismatch review.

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
