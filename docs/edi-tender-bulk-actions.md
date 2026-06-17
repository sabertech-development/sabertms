# EDI Tender Bulk Actions

EDI tender bulk actions use `POST /api/loadboard/loads/tenders/bulk` for reviewed multi-tender operations. The route is authenticated, company scoped, partner scoped, CSRF protected with `x-sabertms-csrf: loads.v1`, idempotent with `idempotency-key`, rate limited by the tender write bucket, audited, and versioned as `edi.tenders.v1`.

STLoads remains the loadboard of record. Bulk actions affect Saber TMS tender workflow state only and do not publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Supported Actions

Supported action tokens are bulk accept, bulk reject, assign owner, reprocess request, archive, export, create task, retry outbound, and mark reviewed. The route first requires `loads.tenders.read`, then enforces action-specific permissions such as `loads.tenders.accept`, `loads.tenders.reject`, `loads.tenders.assign`, `loads.tenders.admin`, `loads.tenders.export`, `loads.tenders.retry`, and `loads.tenders.validation_correction`.

## Preview And Confirmation

Every submitted set is deduplicated and capped at 100 tenders. A preview response must show affected, skipped, blocked, stale, duplicate, expired, restricted, unsafe, and permission-denied records before a confirmed request applies changes. Confirmed requests return row-level `applied`, `blocked`, `skipped`, `stale`, `expired`, `restricted`, or `permission_denied` results.

Bulk accept may create a local Saber TMS load through the tender load-creation contract. Bulk reject changes tender state to rejected. Assign owner and create task preserve tender state while writing workflow evidence. Reprocess request sends the tender back to pending review but cannot mutate archived evidence. Retry outbound is limited to failed or reviewable response states. Archive and mark reviewed preserve audit evidence.

## Audit

Preview writes `customer_tender_bulk_preview`. Confirmed requests write `customer_tender_bulk_confirmed`. Audit metadata includes action, confirmed flag, affected, skipped, blocked, stale, duplicate, expired, restricted, permission-denied, unsafe count, company, actor, partner scope, route, idempotency key, and correlation id. Audit failure returns `customer_tender_bulk_audit_failed`.

## Route Coverage

- `POST /api/loadboard/loads/tenders/bulk`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `POST /api/dashboard/actions/create-task`

