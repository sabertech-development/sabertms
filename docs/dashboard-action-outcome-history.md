# Dashboard Action Outcome History

The Dashboard action outcome history records the latest safe result for Dashboard actions without adding a new API route. Existing Dashboard responses carry `latest_action_outcome` on permitted load, task, and exception rows, plus `latest_action_outcomes` for recent Dashboard-wide actions such as exports and bulk operations.

Covered action families:

- Assign
- Status change
- Push load board
- Create task
- Escalation
- Shift handoff
- Export
- Bulk actions

Outcome fields are intentionally operator-safe: action, actor when permitted, occurred timestamp, result, affected count, skipped count, failed count, reason, correlation id when permitted, and audit reference when permitted. Backend redaction clears actor, correlation id, and audit reference for users without Dashboard admin access. Frontend copy uses plain labels and blocks raw database URLs, SQLSTATE values, stack traces, bearer tokens, credentials, hostnames, and raw provider payload labels.

Storage is additive in `dashboard_action_outcomes`. The existing action routes still write sanitized `search_audit_log` events, and the outcome row keeps `search_audit_log` as the audit reference so release evidence can be traced without exposing raw audit payloads.

