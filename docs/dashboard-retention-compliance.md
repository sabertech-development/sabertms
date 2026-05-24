# Dashboard Retention Compliance

## Scope

Dashboard retention compliance applies to dashboard audit events, exports, activity rows, and health snapshots.

This document defines retention for Saber TMS dashboard data and aligns cleanup with company and regulatory requirements. A legal, customer, tax, billing, insurance, or security retention hold overrides the standard cleanup windows.

## Retention Classes

Dashboard audit events:

- Data: `dashboard_audit_events` and dashboard-scoped `search_audit_log` rows.
- Retention: 24 months.
- Reason: operational accountability, security review, and dispatcher action review.
- Affected routes: `PUT /api/dashboard/preferences`, `POST /api/dashboard/layouts`, `PUT /api/dashboard/layouts/:layout_id`, `DELETE /api/dashboard/layouts/:layout_id`, `POST /api/dashboard/refresh`, `GET /api/dashboard/stream`, `POST /api/dashboard/actions/create-task`, `POST /api/dashboard/actions/assign`, `POST /api/dashboard/actions/status`, `POST /api/dashboard/actions/push-loadboard`, `POST /api/dashboard/bulk`, and `GET /api/dashboard/export`.

Exports:

- Data: dashboard export audit rows in `search_audit_log`; CSV files are streamed and not stored by Saber TMS.
- Retention: 24 months for export audit metadata.
- Reason: export permission review and data access traceability.
- Affected route: `GET /api/dashboard/export`.

Activity rows:

- Data: dashboard activity source rows in `load_events`, task updates, document updates, message metadata, invoice updates, and dashboard-generated loadboard handoff events.
- Retention: 36 months for load activity rows that explain freight movement, tendering, accounting readiness, or customer/carrier communication state.
- Reason: operations history, billing support, claims support, and customer service traceability.
- Affected routes: `GET /api/dashboard/activity`, `GET /api/dashboard`, and `GET /api/dashboard/records/:record_kind/:record_id`.

Health snapshots:

- Data: optional `dashboard_health_snapshots`.
- Retention: 90 days.
- Reason: operational incident review without retaining noisy infrastructure telemetry indefinitely.
- Affected routes: `GET /api/dashboard/health`, `GET /api/dashboard`, `POST /api/dashboard/refresh`, and `GET /api/dashboard/stream`.

## Cleanup Task

A scheduled cleanup task should run outside request handling. Code Engine scheduled jobs or an operations-controlled database job may execute the cleanup after confirming no retention hold applies.

Cleanup SQL targets:

```sql
delete from dashboard_health_snapshots
where checked_at < now() - interval '90 days';

delete from dashboard_audit_events
where created_at < now() - interval '24 months';

delete from search_audit_log
where scope like 'dashboard%'
  and created_at < now() - interval '24 months';

delete from load_events
where created_at < now() - interval '36 months'
  and event_type in (
    'dashboard_refresh',
    'dashboard_activity',
    'stloads_push_queued'
  );
```

Activity cleanup must not remove load events required for active loads, open claims, billing disputes, open invoices, customer disputes, or legal holds.

## Release Gate

Dashboard release is blocked when retention windows, cleanup task ownership, or route impact are undocumented.

Retention policy changes must be reviewed before deploy when they touch dashboard audit events, exports, activity rows, health snapshots, or scheduled cleanup behavior.
