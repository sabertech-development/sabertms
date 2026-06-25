# Reporting Export File Management

Reporting export files are managed through company-scoped report runs. In this pass, `export_id` is the report run id, and the export file state is derived from the completed run, export format, expiry timestamp, redaction state, and `export_ready` flag.

## Routes

- `GET /api/finance/reports/exports` lists completed exports visible to the current company and permission set.
- `GET /api/finance/reports/exports/:export_id/download` downloads the export through the existing audited report export path.
- `POST /api/finance/reports/exports/:export_id/revoke` marks the export unavailable, expires the download immediately, and preserves audit evidence.
- `POST /api/finance/reports/exports/:export_id/regenerate` re-enables a completed export and refreshes the expiry window.

## File Metadata

Each export file response includes format, file size, generated timestamp, expiry timestamp, generating actor, redaction state, download readiness, revocation state, and management routes. Expired or revoked exports must not download. Regeneration is only allowed for completed runs that pass company scope, export permission, restricted-report permission, CSRF, and audit policy.

## Safety

Export management never exposes SQL, stack traces, provider payloads, raw report internals, or cross-company data. Restricted reports remain hidden unless the actor has restricted finance permission. Revoke and regenerate actions are mutation routes and must be audited through `finance_report_export_revoked` and `finance_report_export_regenerated`.
