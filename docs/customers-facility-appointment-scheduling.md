# Customer Facility Appointment Scheduling

Customer facility appointment scheduling is implemented through `GET /api/customers/:id/facility-appointment-scheduling` and `PUT /api/customers/:id/facility-appointment-scheduling`, backed by tenant-scoped `customer_facility_appointment_scheduling` rows.

The integration stores the scheduling provider, credentials reference, scheduling rules, enabled state, links to Loads, links to Tracking, last scheduling failures, notes, and timestamps. The customer detail payload exposes `facility_appointment_scheduling`, and the customer browser renders Facility Scheduling so operators can see whether the customer schedules by email, portal, EDI, API, facility-managed, customer-managed, or no integration.

Credentials are reference-only. Inline passwords, tokens, API keys, secrets, usernames, logins, whitespace-bearing values, and high-entropy values are rejected before persistence. Successful reads and audit snapshots return `customer_facility_scheduling_credentials_redacted` without exposing credentials.

Scheduling rules must be a JSON object. Enabled scheduling requires a non-`none` scheduling provider so operators cannot mark a customer active without an integration owner. Loads and Tracking linkage flags make the dependency explicit for load creation, appointment coordination, tracking exception handling, and failure triage.

Writes require customer update permission, CSRF `customers.v1`, `idempotency-key`, company scope, and route-owned audit. The `customer_facility_appointment_scheduling_update` audit records before and after state, scheduling provider, credentials reference redaction, scheduling rules, enabled state, Loads and Tracking linkage, scheduling failures, idempotency key, and correlation id without exposing credentials.

Stable errors include `missing_customer_facility_scheduling_provider`, `invalid_customer_facility_scheduling_credentials_reference`, `invalid_customer_facility_scheduling_rules`, `customer_facility_appointment_scheduling_query_failed`, `customer_facility_appointment_scheduling_update_failed`, and `customer_facility_appointment_scheduling_audit_failed`.
