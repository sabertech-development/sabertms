# Reporting Run Audit Timeline

The reporting run audit timeline gives support and compliance a redacted sequence of run events. It does not expose credentials, tokens, raw SQL, stack traces, provider payloads, or restricted values.

## Route

`GET /api/finance/reports/runs/:run_id/audit` returns company-scoped timeline events for a selected report run. Each event includes event key, label, timestamp, actor user id when available, route/action, correlation id, safe reason, and redaction marker.

## Events

The timeline covers run created, report executed, export generated/download-ready state, retained, expired, canceled, and failed states. Sharing and revoke events are recorded by the share APIs and reflected in route audit evidence.

## Safety

The route requires reporting read permission, company scope, and restricted-report permission where needed. Normal users receive only support-safe event labels and reasons.
