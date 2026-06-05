# Customer Field Change History

Customer field-level change history is stored in `customer_field_change_history` through `backend/migrations/0196_customer_field_change_history.sql`.

## Route Contract

- `PATCH /api/customers/:id` writes one row per changed customer profile field after the customer update audit succeeds.
- Each row stores previous value, new value, actor, timestamp, route, operation, reason, correlation id, and idempotency key.
- `GET /api/customers/:id` surfaces `field_change_history` in the customer detail envelope.
- `GET /api/customers/:id/change-history` returns a bounded customer history feed.

## Redaction

- Credit fields require `customers.credit.read`.
- Billing fields require `customers.billing` or customer admin permission.
- Contact values require credit, billing, or customer admin permission.
- Restricted rows keep `value_redacted: true` and omit `previous_value` and `new_value`.
- Non-sensitive fields remain visible to normal customer readers.

## Verification

Run `scripts/customers-field-change-history-check.ps1` after changes to customer profile updates, route docs, inspector rendering, migrations, or field redaction policy.

This adds no IBM deployment route, external publication route, or STLoads mutation path.
