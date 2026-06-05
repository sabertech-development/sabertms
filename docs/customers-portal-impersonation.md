# Customer portal impersonation

Customer portal impersonation lets an authorized admin view a customer portal
experience as a specific portal user while recording durable evidence. Sessions
are stored in `customer_portal_impersonation_sessions` and scoped by company and
customer.

## Routes

`POST /api/customers/:id/portal-impersonation/start` starts a session for a
target user. The request requires `target_portal_user_id`, `reason`, and
optional `allow_mutation`. The response includes the impersonation session, the
target portal user, and `mutation_allowed`.

`POST /api/customers/:id/portal-impersonation/:session_id/end` ends an active
session for the actor and records optional end reason.

## Permission

The workflow requires elevated permission through `customers.portal_impersonation`,
`customers.admin`, or the existing admin override. A reason is required before
start. The target user must belong to the same customer and company.

## Mutation Safety

Sessions are read-only by default. Customer data mutation while impersonating is
blocked unless `allow_mutation=true` is explicitly requested and the actor has
admin authority. The response reports `mutation_allowed` so the browser can keep
portal controls read-only when mutation is not allowed.

## Audit

Start and end write `customer_portal_impersonation_start` and
`customer_portal_impersonation_end` audit events with actor, target user,
customer, reason, start/end timestamps, mutation flag, and correlation id.

This workflow does not publish to STLoads, deploy to IBM, or create a hidden
login session. It records an auditable portal-view context for the Customers UI.
