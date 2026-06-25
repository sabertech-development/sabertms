# Reporting Metric Definitions UI

The reporting workspace surfaces metric definitions through the route-backed metric glossary.

## Route

`GET /api/finance/reports/:report_key/metrics` returns business-safe definitions for each metric in a report. The response includes metric key, display label, business definition, calculation rule, source tables or systems, freshness, owner, and caveats.

## UI

The `/reporting` inspector includes a Metric glossary drawer for the selected report. Operators can understand metric meaning without opening docs or reading raw API internals.

## Safety

The route does not expose raw SQL, query plans, database credentials, provider payloads, stack traces, or restricted implementation internals. Restricted reports still require restricted finance permission before metric definitions are returned.
