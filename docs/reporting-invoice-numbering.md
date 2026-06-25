# Reporting Invoice Numbering Policy Coverage

Task 44 adds reporting visibility for company-scoped invoice numbering policy.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/invoice-numbering-policy`

## Accounting Contract

The invoice numbering policy contract covers prefixes, gaps, manual overrides, collision handling, voided invoice behavior, external numbering, and audit state.

## Reporting Visibility

The reporting catalog includes `invoice_numbering_workflow`. Data quality and audit reports surface gap detected, manual override, collision blocked, voided number retained, external number pending, and external number conflict states.

## Tenant Safety

Numbering is company-scoped. Cross-company sequence internals are hidden, and next sequence, external provider detail, manual override reason, and support override notes are redacted without permission.

## Targeted Evidence

- `scripts/reporting-task44-invoice-numbering-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_44_invoice_numbering`
