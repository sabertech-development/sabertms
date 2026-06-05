# Customer Data Retention Policy

Customer data retention policy uses `GET /api/customers/:id/data-retention-policy` and `PUT /api/customers/:id/data-retention-policy`. Storage is tenant scoped in `customer_data_retention_policies` from `backend/migrations/0226_customer_data_retention_policy.sql`.

The policy defines retention periods for `profile`, `contacts`, `locations`, `documents`, `notes`, `audit`, `api_events`, and `portal_users`. Each category stores `retention_period_days`, `legal_hold_override`, and `purge_eligible_after`.

legal hold overrides are enforced before purge eligibility. A global `legal_hold_override` or category-level `legal_hold_override` sets `purge_blocked_reason` to `legal_hold_override` and marks the category ineligible for purge even when its retention period has elapsed.

Purge eligibility is documented in `purge_policy.purge_eligibility` and the customer inspector Data Retention table. This route defines policy and classification only; customer purge execution remains owned by the later purge workflow task.

Writes require customer update permission, CSRF `customers.v1`, `idempotency-key`, company scope, required category validation, positive retention periods, and `customer_data_retention_policy_update` audit evidence. Stable errors include `customer_data_retention_policy_query_failed`, `customer_data_retention_policy_update_failed`, `customer_data_retention_policy_audit_failed`, `invalid_customer_data_retention_period`, `missing_customer_data_retention_category`, `invalid_customer_data_retention_category`, `duplicate_customer_data_retention_category`, `customer_data_retention_legal_hold_override_required`, and `too_many_customer_data_retention_rules`.
