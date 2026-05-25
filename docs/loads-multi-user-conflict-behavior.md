# Loads Multi-Tab and Multi-User Behavior

Loads multi-tab and multi-user behavior is route-owned by the existing optimistic concurrency contract and adds no standalone endpoint.

Loads mutations use current-update conflict protection so stale browser state cannot overwrite newer load state.

## Route Coverage

- `PATCH /api/loadboard/loads/:id/status`
- `PATCH /api/loadboard/loads/:id/contacts`
- `POST /api/loadboard/loads/:id/notes`
- `PATCH /api/loadboard/loads/:id/notes/:note_id/visibility`
- `POST /api/loadboard/loads/:id/attachments`
- `PATCH /api/loadboard/loads/:id/attachments/:attachment_id`
- `DELETE /api/loadboard/loads/:id/attachments/:attachment_id`
- `POST /api/loadboard/loads/:id/claims`
- `PATCH /api/loadboard/loads/:id/claims/:claim_id`
- `POST /api/loadboard/loads/:id/documents`
- `PATCH /api/loadboard/loads/:id/documents/:document_id`
- `DELETE /api/loadboard/loads/:id/documents/:document_id`
- `POST /api/loadboard/loads/:id/carrier-compliance/override`
- `PUT /api/loadboard/loads/:id/legal-hold`
- `POST /api/loadboard/loads/bulk`

## Same User Editing a Load in Two Tabs

When the same user editing a load in two tabs opens the same load twice, each tab keeps the load row `updated_at` value it last received from `GET /api/loadboard/loads` or `GET /api/loadboard/loads/:id`.

State-changing routes send that value as `expected_updated_at`. The first tab to mutate the load may succeed and receives the backend-authoritative updated load state. The second tab still holds the old timestamp and must receive `409 load_updated_by_another_user` when it submits a stale mutation.

The stale tab must restore the last backend-authoritative row, preserve selected load, filters, pagination, and inspector context, and show `Updated by another user. Refresh.`. Refreshing the tab reloads the current row before the operator retries.

## Two Users Editing the Same Load

When two users editing the same load submit competing updates, the backend treats the conflict the same way as two tabs. The current row timestamp belongs to the load, not the browser session. A stale request from any user returns `409 load_updated_by_another_user`.

The response must not leak the other user's private data. The UI message remains terse and route-owned: `Updated by another user. Refresh.`. The operator must refresh before retrying the mutation.

## Bulk Stale Update Handling

`POST /api/loadboard/loads/bulk` accepts `expected_updated_at_by_id` keyed by load id. Current selected loads may continue while stale selected loads return per-row `load_updated_by_another_user` failures. The UI must keep successful rows, restore stale rows to backend-authoritative data where available, and preserve selection and filters for refresh.

## Production Gate

Loads release is blocked when:

- mutation routes omit `expected_updated_at` or equivalent current-update protection
- stale mutations do not return `409 load_updated_by_another_user`
- stale bulk rows cannot be identified per load id
- same-user two-tab behavior can overwrite newer state
- two-user behavior can overwrite newer state
- conflict UI loses selected load, filters, pagination, or inspector context
- conflict UI omits `Updated by another user. Refresh.`
