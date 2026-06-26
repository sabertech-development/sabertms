# Dashboard Support Runbook

This runbook covers the Command Center Dashboard at `/operations/dashboard`.

## Recovery Rules

- Operators keep working from visible routes and avoid manual correction from the Dashboard.
- Support inspects safe summaries, freshness labels, route health, permissions, and redaction state.
- Admins review permission, role, export, and reconciliation evidence when policy allows.
- Engineering reviews source aggregation, route ownership, storage, or dependency behavior only after support confirms the issue with safe evidence.
- Support detail stays collapsed, permissioned, audited, and redacted.

## Fallback Routes

- `/operations`
- `/search`
- `/loads/:load_id`
- `/tasks/:task_id`
- `/documents/:document_id`
- `/reporting`
- `/operations?queue=degraded_sources`
- `/operations/dashboard`

## Issue Matrix

| Issue | Operator Action | Support Inspection | Admin Boundary | Engineering Boundary |
| --- | --- | --- | --- | --- |
| Wrong counts | Refresh, compare visible queue link, then use Operations or Search. | Count summaries, freshness labels, reconciliation warnings. | Review permissioned reconciliation evidence. | Review aggregation after safe summaries disagree. |
| Stale data | Use the last successful refresh label and open the source workspace. | Freshness rows, trust signals, failed-refresh state. | Review source-family freshness evidence. | Review source freshness jobs after tenant scope is confirmed. |
| Route failures | Use the shown fallback route and keep unaffected sections open. | Route-health state, unavailable reason, safe retry status. | Review route-family health evidence. | Review route ownership if fallback also fails. |
| Reconciliation mismatches | Follow the warning route and avoid Dashboard correction. | Mismatch summary, route family, tolerance state, freshness. | Review permissioned mismatch evidence. | Review aggregation after route-owned mismatch is confirmed. |
| Missing work | Search by load, task, customer, carrier, or document. | Filters, role mode, saved preferences, source freshness, permission state. | Review hidden sections or denied route state. | Review ingestion after Search and source workspace disagree. |
| Duplicate work | Open records from Search and avoid duplicate action until ownership is clear. | Related records, selected ids, source labels, activity history. | Review merge or correction permission outside Dashboard. | Review duplicate source mapping after record identity is confirmed. |
| Permission disputes | Use visible routes and ask an admin to review denied state. | Role mode, permission-hidden labels, disabled reason copy. | Review session permissions and role defaults. | Review mapping only when policy and UI state disagree. |
| Redaction disputes | Use the permitted detail route. | Redaction state and safe field labels. | Review whether the role should see the restricted field. | Review policy only when approval and route output disagree. |
| Failed exports | Reduce selected rows or filters, then retry if permitted. | Export review state, selected count, freshness, permission restrictions. | Review export permission and row limit policy. | Review export generation after permission and limits are confirmed. |
| Failed saved views | Keep working from the current route until preferences recover. | Preference save status, offline state, role mode, local preference key. | Review preference route permission if denied. | Review preference storage after repeated save failure. |
| Degraded Command Center dependency | Use cached summaries, then open Operations for current queue work. | Reconciliation freshness and degraded-source signal. | Review dependency health evidence. | Review the read dependency only when Operations is also degraded. |

## Audit And Redaction

Record route, issue type, actor role, fallback used, and redaction state. Normal operators see safe summaries only; restricted internals and secrets stay hidden.
