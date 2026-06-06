# Customer Blocked Carriers

Customer blocked carriers use `GET /api/customers/:id/blocked-carriers` and `PUT /api/customers/:id/blocked-carriers`; customer detail also returns `blocked_carriers`.

Storage is tenant scoped in `customer_blocked_carriers` from `backend/migrations/0242_customer_blocked_carriers.sql`. Each blocked carrier stores the carrier id, reason, effective date, expiration date, approver, override policy, override reason, notes, and active assignment blocked state.

Carrier assignment uses `customer_blocked_carrier_assignment_blockers` to prevent blocked carrier assignment for the customer while the block is active. `customer_blocked_carrier_override_decision` allows an authorized override only when policy permits and an override reason is supplied; otherwise it returns `customer_blocked_carrier_override_required` or `customer_blocked_carrier_override_not_allowed`.

Writes require customer update permission, CSRF `customers.v1`, idempotency, a reason, an approver, valid effective and expiration dates, duplicate carrier protection, and audit through `customer_blocked_carriers_update`. Audit records before and after blocked carriers, active blocker counts, approver evidence, and authorized override evidence.

Stable errors include `customer_blocked_carriers_query_failed`, `customer_blocked_carriers_update_failed`, `customer_blocked_carriers_audit_failed`, `missing_customer_blocked_carrier_reason`, `missing_customer_blocked_carrier_approver`, `invalid_customer_blocked_carrier_date_range`, `duplicate_customer_blocked_carrier`, `too_many_customer_blocked_carriers`, `customer_blocked_carrier_override_required`, and `customer_blocked_carrier_override_not_allowed`.
