# Reporting Accounting Notification Center Coverage

Task 55 adds reporting visibility for accounting notifications.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/notifications`

## Accounting Contract

The notification contract covers billing ready, invoice sent, payment applied, dispute opened, sync failed, overdue, promised-pay missed, approval needed, and export-ready notifications.

## Reporting Visibility

The reporting catalog includes `accounting_notification_workflow`. Reports preserve notification owner, route, state, delivery channel, audit state, and recipient visibility state.

## Recipient Safety

Notification reports are tenant-scoped and do not reveal unauthorized recipients. Preferences, restricted recipient groups, private delivery failures, email addresses, and phone numbers are permissioned.

## Targeted Evidence

- `scripts/reporting-task55-accounting-notifications-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_55_accounting_notifications`
