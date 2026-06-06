# Customer Carrier Preferences

Customer carrier preferences use `GET /api/customers/:id/carrier-preferences` and `PUT /api/customers/:id/carrier-preferences`; customer detail also returns `carrier_preferences`.

Storage is tenant scoped in `customer_carrier_preferences` from `backend/migrations/0241_customer_carrier_preferences.sql`. The record stores `preferred_carrier_ids`, `backup_carrier_ids`, customer-specific carrier notes, `sensitive_carrier_notes`, `assignment_instructions`, and `apply_to_assignment`.

Carrier assignment surfaces these preferences through `customer_carrier_preferences_assignment_summary` and `customer_carrier_preferences_conflicts_for_assignment`. The carrier assignment workflow calls out preferred carriers as matches, backup carriers as fallback matches, and carriers outside the preferred or backup lists return a stable assignment conflict.

Sensitive carrier notes are permission-gated. Actors without `customers.carrier_preferences.sensitive`, `customers.admin`, or `search.admin` receive redacted sensitive carrier notes and a restricted flag; writes containing sensitive notes return `customer_carrier_preference_sensitive_forbidden` unless the actor has that permission.

Writes require customer update permission, CSRF `customers.v1`, idempotency, bounded carrier-id lists, non-nil carrier ids, and audit through `customer_carrier_preferences_update`. Audit snapshots include preferred carriers, backup carriers, customer-specific carrier notes, assignment controls, and a sensitive-note presence flag without storing sensitive note text.

Stable errors include `customer_carrier_preferences_query_failed`, `customer_carrier_preferences_update_failed`, `customer_carrier_preferences_audit_failed`, `customer_carrier_preference_sensitive_forbidden`, `invalid_customer_carrier_preference`, and `too_many_customer_carrier_preferences`.
