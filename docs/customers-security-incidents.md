Customer security incident handling uses
`GET /api/customers/:id/security-incidents` and
`PUT /api/customers/:id/security-incidents`. Incidents are stored in
`customer_security_incidents` from
`backend/migrations/0229_customer_security_incidents.sql`.

The route tracks customer-specific security incidents with incident key, title,
owner, severity, affected systems, status, resolution, details, opened and
resolved timestamps, and notes. Incidents can link to portal users, API
subscriptions, audit events, and tasks through `portal_user_ids`,
`api_subscription_ids`, `audit_event_ids`, and `task_ids`.

Incident details are permission-gated. Operators without
`customers.security_incidents`, `customers.admin`, or `search.admin` can see the
incident title, owner, severity, affected systems, status, and links, but
resolution and sensitive details are replaced with permission-gated labels.
Writes containing resolution or details require the same detail permission.

Writes require customer update/admin permission, CSRF `customers.v1`, and an
`idempotency-key`. Validation rejects missing titles, invalid severity, invalid
status, duplicate incident keys, and oversized incident sets.

Successful writes audit `customer_security_incidents_update` with before and
after owner, severity, affected systems, status, resolution presence, linked
portal users, API subscriptions, audit events, tasks, permission-gated incident
details evidence, correlation id, and idempotency key.
