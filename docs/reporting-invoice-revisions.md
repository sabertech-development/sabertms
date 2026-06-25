# Reporting Rebill And Revised Invoice Flow Coverage

Task 48 adds reporting visibility for rebill and revised invoice flows.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/invoices/:invoice_id/revisions`

## Accounting Contract

The invoice revision contract covers void-and-reissue, corrected invoice, revised invoice, revision history, customer communication, and external accounting sync reversal.

## Reporting Visibility

The reporting catalog includes `invoice_revision_workflow`. Invoice, AR, customer, dispute, audit, and export outputs preserve rebill state, revision lineage, original invoice, replacement invoice, customer communication state, sync reversal state, and double-count control state.

## Double-Count Control

Original and replacement invoices are deduplicated by revision group. Voided originals reconcile to reversal evidence, and replacement invoices are counted once.

## Targeted Evidence

- `scripts/reporting-task48-invoice-revisions-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_48_invoice_revisions`
