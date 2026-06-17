# EDI Tender Accessibility Pass

EDI tender accessibility pass verifies that keyboard, screen-reader, contrast, reduced-motion, table, modal, and action workflows are usable before scope freeze or release.

STLoads remains the loadboard of record. Accessibility changes do not publish, withdraw, close, requeue, book, or mutate STLoads board records.

## Required Coverage

Verify keyboard tabs, filters, tables, detail route, accept/reject modals, reprocess approval, diagnostics, exports, bulk action buttons, and route failure states. Add accessible names, focus order, focus indicators, contrast compliance, reduced-motion behavior, semantic table labels, screen-reader-friendly status messages, and clear disabled-state explanations.

## Checks

Accessibility checks cover keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, and no inaccessible actions. Release is blocked by unlabeled buttons, inaccessible bulk confirmations, keyboard traps, invisible focus, overlapping text, missing table semantics, or status messages that are visual-only.

## Route Coverage

- `/edi`
- `GET /api/auth/session`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `POST /api/loadboard/loads/tenders/bulk`
- `GET /api/loadboard/loads/tenders/export`

