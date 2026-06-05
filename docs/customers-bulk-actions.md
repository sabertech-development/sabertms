# Customer Bulk Actions

Customer bulk actions are a customer-owned preview-then-execute workflow. They add no IBM deployment route, external publication route, or STLoads mutation path.

## Supported Actions

| Action type | Effect | Permission |
| --- | --- | --- |
| `owner_assignment` | Assign an account owner across selected customer rows. | `customers.update` |
| `status_update` | Update selected customer status and load-creation blocking state. | `customers.update` |
| `archive` | Archive selected customers and block new load creation. | `customers.admin` |
| `export` | Confirm and audit a selected-customer export set. | `customers.export` |
| `service_rule_update` | Apply the supplied service-rule note to existing customer service rules. | `customers.service_rule` |
| `document_requirement_update` | Apply the supplied document-requirement note to existing customer document requirements. | `customers.document` |

## Preview Gate

`POST /api/customers/bulk-actions/preview` is mandatory before execution. The preview request carries `action_type`, `customer_ids`, action payload fields, CSRF `customers.v1`, and an `idempotency-key`.

The preview writes `customer_bulk_action_runs` with a unique `preview_token`, requested/affected/skipped customer ids, counts, action payload, and `conflict_summary`. Selection size is capped at 500 customer ids.

## Conflict Policy

Bulk action preview blocks unsafe conflicting rows before execution. The backend skips missing company-scoped rows, already archived archive targets, credit-hold archive targets, archived status-update targets, rows already in the requested status, and rows already assigned to the requested owner.

`POST /api/customers/bulk-actions/execute` requires a valid preview token. Execution rejects runs with conflicts using stable error `customer_bulk_action_conflict`, rejects missing or already-used previews with `customer_bulk_action_preview_required`, and records the run as `executed` only after the action succeeds.

## Audit Requirements

Both preview and execute write customer audit evidence. Audit payloads include the bulk action run id, preview token, action type, status, requested customer ids, affected customer ids, skipped customer ids, conflict summary, idempotency key, correlation id, and `audit_every_affected_customer_id=true`.

Route documentation is maintained in `docs/customers-route-documentation.md` and `apiroutes.md`; the gate is `scripts/customers-bulk-actions-check.ps1`.
