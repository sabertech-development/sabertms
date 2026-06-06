# Customer Data Ownership Labels

Customer data ownership labels use `GET /api/customers/:id/data-ownership-labels` and `PUT /api/customers/:id/data-ownership-labels`. Customer detail also returns `data_ownership_labels` so ownership is visible in the inspector without another request.

## Scope

Each label maps a customer section to one accountable owner group and optional supporting owner groups. Supported sections include profile, contacts, billing rules, service rules, locations, contracts, documents, tenders, claims, invoice disputes, and data quality issues.

## Storage

`backend/migrations/0250_customer_data_ownership_labels.sql` creates `customer_data_ownership_labels` with tenant and customer scope, `customer_section`, `accountable_owner_group`, `supporting_owner_groups`, `task_queue`, `approval_queue`, `data_quality_queue`, escalation owner group, audit owner group, notes, active state, and lookup indexes.

## API

`GET /api/customers/:id/data-ownership-labels` returns `data_ownership_labels` with customer section, accountable owner group, supporting owner groups, task queue, approval queue, data quality queue, escalation owner group, audit owner group, notes, and active state. Stable read failures return `customer_data_ownership_labels_query_failed`.

`PUT /api/customers/:id/data-ownership-labels` replaces the customer label set. Requests must include a valid customer section, accountable owner group, no duplicate section labels, and at most 200 rows. Writes require customer update permission, CSRF `customers.v1`, idempotency, and audit evidence through `customer_data_ownership_labels_update`. Stable write failures include `customer_data_ownership_labels_update_failed`, `customer_data_ownership_labels_audit_failed`, `invalid_customer_data_ownership_section`, `missing_customer_data_ownership_owner_group`, `duplicate_customer_data_ownership_label`, and `too_many_customer_data_ownership_labels`.

## Routing

Backend helpers use ownership labels in tasks, approvals, data quality issues, and audit:

- `customer_data_ownership_route_task_owner`
- `customer_data_ownership_route_approval_owner`
- `customer_data_ownership_route_data_quality_owner`
- `customer_data_ownership_audit_payload`

## Inspector

The `/customers/:customer_id` inspector adds `("data-ownership-labels", "Ownership")`. The table shows each section, accountable owner group, supporting owner groups, task queue, approval queue, data quality queue, and audit owner group.

## Audit And Rollback

The audit payload stores before and after ownership labels, accountable owner groups, supporting owner groups, task queues, approval queues, data quality queues, audit owner groups, active counts, and routing policy evidence. Rollback classification is compensating because production rollback must preserve ownership labels, routing queues, and audit evidence before a forward fix.
