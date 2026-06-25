# Reporting Dunning And Collections Cadence Coverage

Task 39 adds reporting visibility for dunning and collections cadence.

## Routes

- Browser: `/reporting`
- Reporting API: `GET /api/finance/reports`
- Related API: `GET /api/finance/accounting/collections`
- Related API: `GET /api/finance/accounting/customers/:customer_id/collections`

## Accounting Contract

Collections cadence responses include automated reminder stages, templates, promised-pay tracking, escalation, pause rules, customer contact history, AR/aging/customer/overdue report surfaces, permissioned notes, and permissioned communication history.

## Reporting Visibility

The reporting catalog includes `collections_cadence_workflow`. Run snapshots preserve `workflow_coverage` with collection routes, AR/aging/customer/overdue visibility, reminder stages, templates, promised-pay tracking, escalation, pause rules, contact history, and redaction state. Drilldowns route operators to Collections, Customers, AR Aging, Overdue, and Contact History.

## Redaction

Collections notes, private customer terms, communication bodies, payment notes, and bank references are redacted without permission.

## Targeted Evidence

- `scripts/reporting-task39-collections-cadence-check.ps1`
- `apiroutes.md` route-doc key: `reporting_task_39_collections_cadence`
