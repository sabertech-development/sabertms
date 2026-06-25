# Reporting Alert Definitions

Reporting subscriptions are company-scoped notification preferences for the `/reporting` workspace. They do not deliver report data directly from browser reads; delivery workers must re-check company scope, report permissions, restricted-field redaction, unsubscribe state, and audit policy before notifying a user, team, or role target.

## Event Types

| Event type | Definition | Threshold or anomaly policy |
| --- | --- | --- |
| `report_ready` | A requested or scheduled report completed and is available for review. | No threshold is required. Notification payloads may include report title, run id, completion time, row count, and redaction state. |
| `failed` | A requested or scheduled report failed safely. | No threshold is required. Notification payloads must use stable failure codes and must not expose SQL, stack traces, provider payloads, or raw internals. |
| `threshold_exceeded` | A report metric crossed a configured bound. | `threshold` is a JSON object documenting the metric key, comparison, value, and optional time window. Missing or non-object threshold payloads are rejected. |
| `anomaly` | A report run produced a value outside approved operating expectations. | The anomaly definition must be documented per report before delivery is enabled, including metric key, baseline source, tolerance, and review owner. |
| `export_expiring` | A report export is nearing its download expiration window. | No threshold is required unless a report owner sets a custom warning window in the threshold JSON object. |

## Target Scope

Supported target scopes are `user`, `team`, and `role`. The API stores the requested scope, but delivery remains policy-gated: team and role notifications must resolve to users in the same company and must not expand restricted report visibility. A user who cannot view a restricted report may receive only safe metadata and access-request copy.

## Audit And Unsubscribe

Every subscription read, create, update, and delete is audited through the finance reporting route layer. Unsubscribe behavior is represented by `DELETE /api/finance/reports/subscriptions/:subscription_id`; pause and resume use `PATCH /api/finance/reports/subscriptions/:subscription_id` with `enabled=false` or `enabled=true`. Mutations require the finance CSRF header and reporting run permission, and all mutation queries include company and owner predicates.
