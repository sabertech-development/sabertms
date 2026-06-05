# Customer Service Failures

Customer service failures provide a tenant-scoped workflow for tracking service misses from the Customers inspector. The data is stored in `customer_service_failures` by `backend/migrations/0177_customer_service_failures.sql` and is exposed through `GET /api/customers/:id`, `GET /api/customers/:id/service-failures`, and `PUT /api/customers/:id/service-failures`.

Failures link to the customer and can optionally link to a load, task, and scorecard snapshot. Each failure tracks failure number, failure type, status, root cause, owner, resolution, occurred/resolved timestamps, customer-facing note, and internal note. Failure numbers and failure types are required, and failure numbers are unique within the customer. Supported statuses are `open`, `investigating`, `customer_review`, `corrective_action`, `resolved`, and `closed`.

Customer-facing notes and internal notes are stored separately. The inspector surfaces customer-facing notes directly and indicates that an internal note exists without turning it into customer-facing text.

Mutations require customer update permission, company scope, CSRF `customers.v1`, idempotency, stable service failure validation errors, and `customer_service_failures_update` audit evidence with before and after values. This feature adds no IBM deployment route, external publication route, or STLoads mutation path.

Run `scripts/customers-service-failures-check.ps1` after changing service failure storage, validation, inspector rendering, route documentation, or rollback classification.
