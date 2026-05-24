# Dashboard Export Controls

## Scope

Dashboard export controls apply to `GET /api/dashboard/export`.

## Permission

Dashboard exports require export permission. A user must have `search.export` or `search.admin`.

Denied export requests return `dashboard_export_forbidden` and do not query dashboard export data.

## Audit

Every dashboard export attempt writes `search_audit_log`.

Audit entries include:

- Actor user id.
- Company.
- Route: `GET /api/dashboard/export`.
- Operation: `export`.
- Section and filters.
- Row count.
- Max rows.
- Frequency bucket.
- Correlation id.
- Success or rejection state.

Audit filters must not contain secrets, session cookies, bearer tokens, shared secrets, or full request payload dumps.

## Limits

Export size is capped by `DASHBOARD_EXPORT_MAX_ROWS`. The current max rows value is 100.

Export frequency is controlled by the dashboard export rate limit bucket, `DashboardRateLimitBucket::Export`. Repeated exports beyond the configured route limit return HTTP 429 with `rate_limited`.

The export control release gate fails if export permission, audit row count, max rows, or frequency controls are removed.
