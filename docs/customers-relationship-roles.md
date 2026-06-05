# Customer Relationship Roles

Customer relationship roles are stored in `customer_relationship_roles` through `backend/migrations/0197_customer_relationship_roles.sql`.

## Supported Roles

- Broker rep
- Sales rep
- Operations owner
- Billing owner
- Escalation owner
- Executive sponsor

## Route Contract

- `GET /api/customers/:id` surfaces `relationship_roles` in the customer detail envelope.
- `GET /api/customers/:id/relationship-roles` returns relationship roles with owner user id, owner email, owner name, owner queue, task routing flag, escalation owner flag, and notes.
- `PUT /api/customers/:id/relationship-roles` replaces the customer role set with CSRF, idempotency, company scope, stable validation errors, and `customer_relationship_roles_update` audit evidence.
- `POST /api/customers/:id/tasks` uses relationship roles to default task assignee or queue when the request does not provide explicit routing.

## Routing Rules

- Billing review tasks route to the billing owner when that role has `routes_tasks`.
- Customer update, document request, load follow-up, and internal admin tasks route to the operations owner when that role has `routes_tasks`.
- Escalation ownership is available for customer follow-up and exception ownership through the `escalation_owner` flag.
- Explicit task assignee or queue values in the request are preserved.

## Verification

Run `scripts/customers-relationship-roles-check.ps1` after changes to relationship roles, task routing defaults, customer route docs, inspector rendering, migrations, or audit behavior.

This adds no IBM deployment route, external publication route, or STLoads mutation path.
