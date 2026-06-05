# Customer Onboarding Checklist Templates

Customer onboarding checklist templates define repeatable setup work for
onboarding customers. Templates can target a customer type, a customer segment,
or the specific customer record, and each template contains ordered checklist
items that generate customer onboarding tasks.

## Storage

Templates are stored in `customer_onboarding_checklist_templates` and items are
stored in `customer_onboarding_checklist_items`. Both tables are scoped by
`company_name` and `customer_id`.

Templates store name, customer type, segment key, active state, and timestamps.
Items store item key, title, task type, queue, owner user id, due offset days,
required state, sort order, generated task id, and timestamps. Generated task
links allow the customer profile to track checklist completion and owner through
the real task row. The apply response returns created tasks for newly generated
checklist work.

## Routes

`GET /api/customers/:id/onboarding-checklist-templates` returns configured
templates and items with generated task and completion state.

`PUT /api/customers/:id/onboarding-checklist-templates` replaces templates for a
customer with CSRF, idempotency, validation, and audit evidence.

`POST /api/customers/:id/onboarding-checklist-templates/apply` creates customer
tasks for unapplied active checklist items. Created tasks use source
`customer_onboarding_checklist` and link back to the checklist item id.

## Validation

Templates are bounded to 25 per customer and items are bounded to 50 per
template. Template names and item titles are required. Template targeting is
deduped by name, customer type, and segment key. Item keys are deduped inside a
template. Due offsets must be between -30 and 365 days. Task type and queue reuse
the existing customer task validation contract.

## Audit

Template updates and applies write customer audit evidence with before/after
template snapshots, item count, owner count, generated task count, completed item
count, idempotency key when present, and correlation id.
