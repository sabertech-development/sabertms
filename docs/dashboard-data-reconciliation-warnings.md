# Dashboard Data Reconciliation Warnings

Task 88 adds Dashboard data reconciliation warnings without adding a new backend route, migration, IBM deployment route, build step, commit, push, or deploy.

## Behavior

Dashboard responses compare route-owned Dashboard counts against safe source-tab count contracts for:

- Loads
- Tasks
- Documents
- Tracking
- EDI/Tenders
- Load boards
- LTL orders
- Activity

When the absolute difference is greater than the configured tolerance, the response includes a `data_reconciliation_mismatch` warning. When a source family is degraded, the response includes `data_reconciliation_degraded_source`.

Admin users may receive `route_family`, `source_count`, `dashboard_count`, `tolerance`, and `correlation_id` evidence. Non-admin users receive only the safe route family and message so restricted operational counts and correlation ids are not exposed.

## Route Coverage

Changed Dashboard response routes:

- `GET /api/dashboard`
- `POST /api/dashboard/refresh`
- `GET /api/dashboard/stream`

Compared source route families:

- `GET /api/loads`
- `GET /api/tasks`
- `GET /api/documents`
- `GET /api/tracking`
- `GET /api/edi`
- `GET /api/tenders`
- `GET /api/loadboards`
- `GET /api/ltl/orders`
- `GET /api/operations/activity`

The browser route `/dashboard` renders reconciliation warnings in a safe banner. Mismatches are also logged through Dashboard audit evidence with route family, company, source count, dashboard count, tolerance, and correlation id when available.

## Stable Warning Codes

- `data_reconciliation_mismatch`
- `data_reconciliation_degraded_source`
