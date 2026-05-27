# EDI Tender Multi-Tab and Multi-User Behavior

EDI tender multi-tab and multi-user behavior is owned by the existing tender `expected_updated_at` concurrency contract and adds no standalone endpoint.

## Route Coverage

- GET /api/loadboard/loads/tenders
- GET /api/loadboard/loads/tenders/:tender_id
- POST /api/loadboard/loads/tenders/:tender_id/accept
- POST /api/loadboard/loads/tenders/:tender_id/reject
- POST /api/loadboard/loads/tenders/:tender_id/hold
- POST /api/loadboard/loads/tenders/:tender_id/owner
- POST /api/loadboard/loads/tenders/:tender_id/pricing-review
- POST /api/loadboard/loads/tenders/:tender_id/capacity-review
- POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution
- POST /api/loadboard/loads/tenders/:tender_id/validation-resolution
- POST /api/loadboard/loads/tenders/:tender_id/retry-response

## Same User Editing a Tender in Two Tabs

When the same user editing a tender in two tabs opens the same tender twice, each tab keeps the tender row `updated_at` value it last received.

State-changing tender routes send that value as `expected_updated_at`. The first tab to mutate the tender may succeed. The second tab still has the old timestamp and must receive HTTP 409 `customer_tender_updated_by_another_user` if it submits stale work.

The stale tab must preserve selected tender, filters, pagination, visible rows, draft reason text, and inspector context, then show `Updated by another user. Refresh.` before retry.

## Two Users Editing the Same Tender

When two users editing the same tender submit competing updates, the backend treats the conflict the same way as two tabs. The timestamp belongs to the tender row, not the browser session.

The conflict response includes `superseded_by_update`, `current_updated_at`, and `refresh_route`. The UI must refresh through `GET /api/loadboard/loads/tenders/:tender_id` or the current list route before retrying.

## Stale Update Handling

Missing or malformed guards return `customer_tender_concurrency_required`.

Stale guards return `customer_tender_updated_by_another_user`.

The browser keeps operator work visible and does not overwrite newer backend state.

## Production Gate

EDI tender release is blocked when:

- tender mutation routes omit `expected_updated_at`
- stale tender writes can overwrite newer state
- same-user two-tab behavior can overwrite newer state
- two-user behavior can overwrite newer state
- the UI loses selected tender, filters, pagination, visible rows, draft reason text, or inspector context
- the UI omits `Updated by another user. Refresh.`
- refresh cannot reload backend-authoritative tender state

STLoads remains the loadboard of record.
