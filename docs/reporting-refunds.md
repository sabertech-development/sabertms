# Reporting Refund Workflow Coverage

Task 49 adds reporting visibility for refund workflows.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/refunds`
- Related API: `POST /api/finance/accounting/refunds`

## Accounting Contract

The refund workflow contract covers customer overpayment, unapplied cash, refund approval, refund method, status, GL impact, audit evidence, source payment, customer, AR impact, statement impact, and reconciliation state.

## Reporting Visibility

The reporting catalog includes `refund_workflow`. Refund reporting connects to payment, customer, AR, statement, GL mapping, and reconciliation reports.

## Redaction

Payment method details, bank references, processor references, private approval notes, and restricted GL details are redacted. Refund reporting is permissioned, audited, and reconciles to AR/payment state.

## Targeted Evidence

- `scripts/reporting-task49-refunds-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_49_refunds`
