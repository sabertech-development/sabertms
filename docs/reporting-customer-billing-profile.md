# Reporting Customer Billing Profile Coverage

Task 45 adds reporting visibility for customer billing profile requirements.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/customers/:customer_id/billing-profile`

## Accounting Contract

The billing profile contract covers customer terms, billing contact, delivery method, invoice format, PO requirements, required documents, dispute contact, credit hold, and portal visibility.

## Reporting Visibility

The reporting catalog includes `customer_billing_profile_workflow`. Readiness and data quality reports surface missing or invalid billing profile fields, invoice blockers, customer-specific requirements, validation state, and permission state.

## Redaction

Restricted billing contacts, dispute contacts, private contact details, internal customer notes, and private credit-hold reasons are permissioned and redacted where required.

## Targeted Evidence

- `scripts/reporting-task45-customer-billing-profile-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_45_customer_billing_profile`
