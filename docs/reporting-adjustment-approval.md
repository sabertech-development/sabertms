# Reporting Adjustment Approval Workflow Coverage

Task 47 adds reporting visibility for adjustment approval workflows.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/adjustments`

## Accounting Contract

The adjustment approval contract covers write-offs, discounts, rebills, corrections, tax changes, closed-period changes, and manual line item edits.

## Reporting Visibility

The reporting catalog includes `adjustment_approval_workflow`. Run snapshots and exports preserve approval state, approver, reason, amount, source invoice, audit evidence state, and export permission state.

## Governance

Pending and rejected governed changes cannot be hidden. Adjustment queues and history are exportable where permission allows, with restricted notes and support evidence redacted.

## Targeted Evidence

- `scripts/reporting-task47-adjustment-approval-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_47_adjustment_approval`
