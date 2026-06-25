# Reporting Role-Based Accounting Views Coverage

Task 56 adds reporting visibility for role-based accounting views.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/role-views`

## Accounting Contract

The role-views contract covers AR clerk, billing specialist, accounting manager, collections, controller, support, and read-only executive roles.

## Reporting Visibility

The reporting catalog includes `role_based_accounting_views_workflow`. Reports and dashboards preserve visible metric, allowed action, restricted field state, export permission state, diagnostic visibility state, and redaction state by role.

## Least Privilege

Role-based accounting reports and dashboards match backend permissions and redaction policy. Permission mismatches fail closed and least-privilege defaults apply.

## Targeted Evidence

- `scripts/reporting-task56-role-based-accounting-views-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_56_role_based_accounting_views`
