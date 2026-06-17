# EDI Tender Post-Deploy Smoke

EDI tender post-deploy smoke defines deployed-app smoke coverage for the EDI / Tenders route family after a release is available in an approved environment.

STLoads remains the loadboard of record. Smoke checks must not publish, withdraw, close, requeue, book, or mutate STLoads board records outside approved local Saber TMS tender workflow test records.

## Deployed-App Smoke Coverage

Verify loading `/edi`, filtering views, opening detail, accept/reject guard behavior, failed route rendering, reprocess guard behavior, acknowledgment display, exports, degraded state, bulk preview, and no blank screen. Smoke evidence must record route coverage, environment, image tag, tested user, company, partner scope, correlation id, audit ids, and unresolved blocker notes.

## Route Coverage

- `/edi`
- `GET /api/auth/session`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/acknowledgments`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `POST /api/loadboard/loads/tenders/bulk`
- `GET /api/loadboard/loads/tenders/export`

## Checks

Tests cover smoke script pass, smoke script failure, missing evidence, stale evidence, route coverage mismatch, and release blocker reporting. Any missing evidence or stale image tag blocks signoff.

