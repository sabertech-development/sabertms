# Reporting Custom Report Policy

Current production policy: Reporting uses a fixed, approved finance report catalog.

Custom report creation, cloning, ad hoc SQL, arbitrary field selection, and user-defined data source joins are not enabled in `/reporting`.

Rationale:

- Finance reports contain restricted financial fields and must preserve source lineage, redaction, export audit, retention, and company scope.
- Approved reports are versioned in backend report definitions and protected by reporting permissions.
- Saved presets may store filter/date/export setup for approved reports only; they do not create custom report definitions.

Routes:

- Enabled: `GET /api/finance/reports/catalog`
- Enabled: `GET /api/finance/reports?include_runs=true`
- Enabled: `POST /api/finance/reports/:report_key/run`
- Not enabled: custom report builder routes

Future custom reporting must define permissions, approved sources, safe fields, validation, approval workflow, versioning, audit operations, redaction policy, and migration/rollback evidence before any route is added.
