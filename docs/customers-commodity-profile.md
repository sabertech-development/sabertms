# Customer Commodity Profile

Customer commodity profile uses `GET /api/customers/:id/commodity-profile` and `PUT /api/customers/:id/commodity-profile`; customer detail also returns `commodity_profile`.

Storage is tenant scoped in `customer_commodity_profiles` from `backend/migrations/0243_customer_commodity_profiles.sql`. The profile stores common commodities, handling requirements, temperature requirements, hazmat state, value risk, packaging notes, carrier compliance requirement links, document requirements, and whether the profile applies to New Load defaults.

New Load uses `customer_commodity_profile_new_load_defaults` to apply commodity defaults when `apply_to_new_load=true`. The default summary carries the default commodity, temperature requirements, hazmat state, and value risk evidence so New Load can prefill or warn without fabricating values.

Carrier compliance and document requirements are linked through `customer_commodity_profile_carrier_compliance_links` and `customer_commodity_profile_document_requirement_links`. Those links let customer commodity profile requirements line up with carrier compliance controls and document requirements.

Writes require customer update permission, CSRF `customers.v1`, idempotency, bounded commodity and requirement lists, valid temperature range, and audit through `customer_commodity_profile_update`. Audit records before and after profile snapshots plus New Load, carrier compliance, and document requirements evidence.

Stable errors include `customer_commodity_profile_query_failed`, `customer_commodity_profile_update_failed`, `customer_commodity_profile_audit_failed`, `invalid_customer_commodity_profile`, `invalid_customer_commodity_temperature_range`, and `too_many_customer_commodity_profile_values`.
