# Reporting Remittance And Payment Instruction Coverage

Task 46 adds reporting visibility for remittance and payment instruction policy.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/remittance-policy`

## Accounting Contract

The remittance policy contract covers ACH, wire, check, lockbox, remittance email, masked bank detail, and approved instruction visibility rules.

## Reporting Visibility

The reporting catalog includes `remittance_policy_workflow`. PDFs, statements, exports, portal reports, and invoice reporting preserve instruction type, visibility surface, masked state, approved instruction set, and permission state.

## Redaction

Full bank account numbers, routing numbers, wire reference details, ACH originator details, internal bank notes, and unmasked remittance payloads are redacted. Remittance reporting never exposes unmasked banking data to unauthorized users.

## Targeted Evidence

- `scripts/reporting-task46-remittance-policy-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_46_remittance_policy`
