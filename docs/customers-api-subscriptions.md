# Customer API subscriptions

Customer API subscriptions support customer webhook/API subscriptions for load
updates, tracking updates, documents, invoices, and tender events. Records are
stored in `customer_api_subscriptions`, scoped by company and customer, and are
returned as `api_subscriptions` on the customer detail response.

`GET /api/customers/:id/api-subscriptions` returns the customer subscription
list with endpoint, event types, status, owner, last delivery state, and safe
redaction indicators. Secrets and tokens are never returned as raw values.

`PUT /api/customers/:id/api-subscriptions` replaces the customer subscription
set. The request stores endpoint, event types, status, owner, last delivery
state, approved secret reference, and notes. Supported event types are
`load_update`, `tracking_update`, `document`, `invoice`, and `tender_event`.
Supported statuses are `active`, `paused`, and `disabled`.

Redact secrets and tokens. The route rejects inline token, password, secret,
API key, or raw high-entropy values with
`customer_api_subscription_secret_forbidden`; accepted references are redacted
in responses and audit snapshots with
`customer_api_subscription_secret_redacted`.

Subscription changes write `customer_api_subscriptions_update` audit evidence
with actor, customer, endpoint redaction, event types, status, owner, last
delivery state, idempotency key, and correlation id.
