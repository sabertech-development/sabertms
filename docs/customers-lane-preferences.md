# Customer Lane Preferences

Customer lane preferences are stored in `customer_lane_preferences` and returned as `lane_preferences` on `GET /api/customers/:id` and `GET /api/customers/:id/lane-preferences`.

The policy stores preferred lanes, restricted lanes, preferred equipment, service expectations, special instructions, and workflow flags for New Load and tender workflows.

New Load and tender workflows use the same conflict helpers. Restricted lanes surface conflicts before load creation, and preferred equipment mismatches surface as operator warnings before a load or tender is accepted.

The customer inspector shows preferred lanes, restricted lanes, preferred equipment, service expectations, special instructions, New Load applicability, Tender applicability, and current conflict summaries.

Preference changes use `PUT /api/customers/:id/lane-preferences` with CSRF, idempotency, tenant-scoped customer lookup, and `customer_lane_preferences_update` audit evidence to audit preference changes.
