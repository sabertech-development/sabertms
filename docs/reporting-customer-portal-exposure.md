# Reporting Customer Portal Exposure Coverage

Task 50 adds reporting visibility for customer portal accounting exposure.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/customer-portal-exposure`

## Accounting Contract

The customer portal exposure contract covers invoice list, PDF download, payment status, disputes, statement download, restricted field rules, portal visibility state, and access audit.

## Reporting Visibility

The reporting catalog includes `customer_portal_exposure_workflow`. Portal exposure reports clearly show what customers can and cannot see across invoice, PDF, payment, dispute, and statement surfaces.

## Internal Field Protection

Portal-facing reports cannot expose internal-only accounting fields such as margin, carrier cost, internal notes, support diagnostics, bank references, GL mapping, approval notes, or provider payloads.

## Targeted Evidence

- `scripts/reporting-task50-customer-portal-exposure-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_50_customer_portal_exposure`
