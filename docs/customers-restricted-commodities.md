# Customer Restricted Commodities

Customer restricted commodities use `GET /api/customers/:id/restricted-commodities` and `PUT /api/customers/:id/restricted-commodities`; customer detail also returns `restricted_commodities`.

Storage is tenant scoped in `customer_restricted_commodities` from `backend/migrations/0244_customer_restricted_commodities.sql`. Each rule stores prohibited commodities or restricted commodities, restricted commodity handling rules, effective and expiration dates, the New Load restriction type, approval requirements, approver role, override allowance, override reason policy, and notes.

New Load uses `customer_restricted_commodity_decisions_for_new_load` to block or warn during New Load creation. Restriction type `block` returns `customer_restricted_commodity_blocked`, `warn` returns an operator warning, and `approval_required` returns `customer_restricted_commodity_approval_required`.

Restricted commodity overrides use `customer_restricted_commodity_override_decision`. Overrides are rejected with `customer_restricted_commodity_override_not_allowed` when policy does not permit them and with `customer_restricted_commodity_override_required` when a required override reason is missing.

Writes require customer update permission, CSRF `customers.v1`, idempotency, commodity names, handling rules, valid restriction types, valid date ranges, duplicate protection, and audit through `customer_restricted_commodities_update`. Audit records before and after rules, New Load decisions, approval counts, and override evidence.

Stable errors include `customer_restricted_commodities_query_failed`, `customer_restricted_commodities_update_failed`, `customer_restricted_commodities_audit_failed`, `missing_customer_restricted_commodity_name`, `missing_customer_restricted_commodity_handling_rule`, `invalid_customer_restricted_commodity_type`, `duplicate_customer_restricted_commodity`, `too_many_customer_restricted_commodities`, `customer_restricted_commodity_blocked`, `customer_restricted_commodity_approval_required`, `customer_restricted_commodity_override_required`, and `customer_restricted_commodity_override_not_allowed`.
