# Reporting Credit Memo Workflow Coverage

Task 37 adds reporting visibility for credit memo workflows where Accounting and Reporting intersect.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Reporting API: `POST /api/finance/reports/:report_key/run`
- Related API: `GET /api/finance/accounting/credit-memos`
- Related API: `POST /api/finance/accounting/credit-memos`
- Related API: `POST /api/finance/accounting/credit-memos/:credit_memo_id/approve`
- Related API: `POST /api/finance/accounting/credit-memos/:credit_memo_id/apply`
- Related API: `POST /api/finance/accounting/credit-memos/:credit_memo_id/void`
- Related API: `GET /api/finance/accounting/credit-memos/:credit_memo_id/audit`

## Accounting Contract

Credit memo routes are company scoped and permissioned:

- Reads require `finance.accounting.read`.
- Create/apply require `finance.accounting.write`.
- Approve requires `finance.accounting.approve`.
- Void requires `finance.accounting.void`.
- Mutations require `x-sabertms-csrf: finance.v1` and `idempotency-key`.

The contract ties credit memos to invoices, customers, disputes, payments, AR aging, statements, accounting periods, approvals, and audit evidence. Closed-period rules fail closed through `finance_accounting_period_closed`.

## Reporting Visibility

The reporting catalog includes `credit_memo_workflow`. Runs preserve `workflow_coverage` in the snapshot, exports include that snapshot under existing redaction rules, and the UI drilldowns route operators to Accounting, AR Aging, Payments, Disputes, and Statements context.

## Redaction

Private dispute notes, payment notes, bank references, tax identifiers, customer financial terms, and restricted finance values are redacted without restricted permission.

## Targeted Evidence

- `scripts/reporting-task37-credit-memo-workflow-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_37_credit_memo_workflow`
