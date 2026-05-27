# EDI Tender Frontend Interaction Tests

EDI tender frontend interaction tests cover the production `/edi` operator workflow from backend-owned tender rows. These tests must prove the UI supports saved views, filters, sorting, selection, inspector review, accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation correction, response retry, load creation, export, raw payload permissions, empty state, loading state, error state, partial failure, permission-restricted states, keyboard navigation, and responsive layout.

STLoads remains the loadboard of record. Frontend interaction tests verify Saber TMS presentation, route targeting, permission gating, and local interaction state only. They must not publish, withdraw, close, requeue, book, chat, or otherwise mutate STLoads board records.

## Required Interaction Coverage

| Area | Required Tests |
| --- | --- |
| Saved views | Default operator queues, custom saved views, user-scoped storage keys, selected view filtering, no demo rows |
| Filters | Search, status, customer, partner, date range, deadline, lane, mode, owner, pickup, delivery, equipment, commodity, pricing, capacity, duplicate, validation, EDI/API, archive scope |
| Sorting | URL round trip, persisted sort key, deterministic tie breakers, permission-aware accounting sorts |
| Selection | Keyboard and click selection, preserved selection after refresh, cleared selection when row disappears, inspector open/close |
| Inspector | Summary, SLA, versions, cancellation, customer/partner, route/stops, requirements, pricing, capacity, duplicate/conflict, payload, legal hold, validation, related load, response history, partner ack, notes, audit, degradation, actions |
| Actions | Accept, reject, hold, owner assignment, pricing review, capacity review, duplicate resolution, validation correction, response retry, create load, link load, export, task creation, raw payload audit |
| Permission-restricted states | Financial columns, margin, raw payload, parsed payload, partner config, pricing review, capacity review, duplicate resolution, validation correction, retry, create load, export, legal hold |
| Empty/loading/error | Loading state, true empty state, filtered empty state, backend error state, offline state, rate limited state, partial failure, degraded dependency state |
| Keyboard navigation | ArrowUp, ArrowDown, Enter, Escape, ignored input-field keys, selected row focus, inspector-aware layout |
| Responsive layout | Dense desktop table, horizontal scroll, compact command bar wrapping, mobile inspector sheet, no card-style row replacement |

## Route Expectations

Frontend interaction tests use `GET /api/auth/session`, `GET /api/loadboard/loads/tenders`, `GET /api/loadboard/loads/tenders/export`, `POST /api/loadboard/loads/tenders/:tender_id/accept`, `POST /api/loadboard/loads/tenders/:tender_id/reject`, `POST /api/loadboard/loads/tenders/:tender_id/hold`, `POST /api/loadboard/loads/tenders/:tender_id/owner`, `POST /api/loadboard/loads/tenders/:tender_id/pricing-review`, `POST /api/loadboard/loads/tenders/:tender_id/capacity-review`, `POST /api/loadboard/loads/tenders/:tender_id/duplicate-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution`, `POST /api/loadboard/loads/tenders/:tender_id/retry-response`, `POST /api/loadboard/loads/tenders/:tender_id/create-load`, and `POST /api/dashboard/actions/create-task`.

Interaction tests must verify that browser-generated requests preserve backend route names, `x-sabertms-csrf: loads.v1` for tender mutations, `idempotency-key`, `expected_updated_at`, selected tender id, current filters, and current pagination when applicable.

## Completion Standard

This task is complete when focused frontend tests prove that the EDI / Tenders tab is usable without demo data, placeholder rows, unsafe hidden actions, broken permission gates, inaccessible controls, lost selection, lost filters, or toy responsive behavior.
