# Customer offboarding workflow

Customer offboarding tracks the customer lifecycle out of active operation without
deleting historical records. The workflow stores state, reason, owner, effective
date, review completion, portal access removal evidence, completion metadata,
and blockers in `customer_offboarding_workflows`.

## Storage

`customer_offboarding_workflows` is scoped by `company_name` and `customer_id`
with one workflow per customer. The workflow state is one of `not_started`,
`reviewing`, `blocked`, `ready`, `completed`, or `cancelled`.

The table preserves historical records. Offboarding does not delete customer
profile, loads, invoices, documents, tasks, audit, or portal-user records. Portal
access removal disables active or invited customer portal users and clears their
visible record flags.

## Routes

`GET /api/customers/:id/offboarding` returns the current workflow and blockers
for open load review, open invoice review, document retention review, and portal
access removal.

`PUT /api/customers/:id/offboarding` updates the workflow with CSRF and
idempotency protection. Requests include state, reason, owner user id, effective
date, `open_load_review_completed`, `open_invoice_review_completed`,
`document_retention_review_completed`, and `portal_access_removed`.

## Blocking Rules

`ready` and `completed` states are blocked with `customer_offboarding_blocked`
when required open items remain. The blocker response includes live counts and
review fields so operators can resolve the exact condition.

Completion requires a reason, an effective date, open load review, open invoice
review, document retention review, portal access removal, and clear blockers.

## Audit

Successful mutations write `customer_offboarding_update` audit evidence with
before and after workflow state, changed fields, blocker count, owner, effective
date, review flags, portal access removal state, idempotency key, actor, company,
and correlation id.

## Non-Goals

This workflow does not hard-delete customers, loads, invoices, documents, tasks,
portal users, or audit rows. Retention cleanup remains a separate reviewed
governance task.
