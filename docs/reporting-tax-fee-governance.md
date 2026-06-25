# Reporting Tax And Fee Governance Coverage

Task 40 adds explicit reporting visibility for tax and fee governance.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/tax-fee-policy`

## Accounting Contract

The tax/fee policy contract defines unsupported, exempt, taxable, fee-included, fee-excluded, jurisdiction-required, and ambiguous fail-closed states. Unsupported or ambiguous policy fails closed without partial or implied tax/fee totals.

## Reporting Visibility

The reporting catalog includes `tax_fee_governance_workflow`. Run snapshots preserve `workflow_coverage` with the tax-fee policy route, invoice line item, AR, aging, statement, PDF, and sync surfaces. Exemption state, jurisdiction state, fee inclusion state, policy result, and blocked-total reason remain visible where policy allows.

## Exports And Redaction

CSV, XLSX, and PDF exports preserve exemption and jurisdiction states while suppressing partial totals for unsupported or ambiguous policy. Customer tax identifiers, private exemption certificates, and support-only jurisdiction override notes are redacted without permission.

## Targeted Evidence

- `scripts/reporting-task40-tax-fee-governance-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_40_tax_fee_governance`
