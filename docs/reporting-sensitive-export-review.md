# Reporting Sensitive Export Review

Sensitive export review is enforced by the backend export route, not only by browser UI. A direct export URL cannot bypass review when the selected run is high risk.

## Review Triggers

Exports require review when any of these conditions are present:

- Restricted finance report keys such as load revenue, carrier cost, margin summary, or fuel/IFTA.
- Large exports with at least 1,000 rows.
- Cross-functional datasets such as margin summary, fuel/IFTA, document billing, or audit activity.
- External recipients declared on the export review request.

## Routes

- `POST /api/finance/reports/runs/:run_id/export-review` creates a pending review record on the company-scoped report run.
- `POST /api/finance/reports/runs/:run_id/export-review/:review_id/approve` approves the review and records reviewer, decision, reason, and timestamp.
- `POST /api/finance/reports/runs/:run_id/export-review/:review_id/reject` rejects the review and preserves the rejection reason and timestamp.

All mutation routes require authenticated company scope, finance CSRF, export permission, restricted-report permission where needed, and audit. The review record is stored in the report run snapshot under `export_review`, including review id, status, required flag, risk reasons, requester, reviewer, decision, reason, timestamp, and external recipient count.

## Export Enforcement

`GET /api/finance/reports/runs/:run_id/export` evaluates risk before returning a file. If review is required and not approved, the route audits `finance_report_export_denied` with reason `export_review_required` and returns a stable review error. Rejected reviews continue to block export until a new approved review replaces the decision.

The browser route `/reporting` shows risk reasons and approval status before export. Export buttons remain disabled for review-required runs until approval exists.
