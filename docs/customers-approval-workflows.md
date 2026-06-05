# Customer Approval Workflows

Customer approval workflows provide tenant-scoped governance for high-impact customer changes. The data is stored in `customer_approval_workflows` by `backend/migrations/0179_customer_approval_workflows.sql` and is exposed through `GET /api/customers/:id`, `GET /api/customers/:id/approval-workflows`, `POST /api/customers/:id/approval-workflows`, and `PATCH /api/customers/:id/approval-workflows/:approval_id`.

Approval workflows cover credit limit changes, payment term changes, rate changes, billing rule changes, merge, archive, and blocked status removal. Each workflow tracks approval type, status, requested change summary, effective route, requester, approver, requested timestamp, approval timestamp, reason, and rejection notes.

Operators with customer update permission can request approval with CSRF `customers.v1` and idempotency. Customer admin permission is required to approve or reject. Decision routes record `customer_approval_approved` or `customer_approval_rejected` audit evidence with before and after values. Approval requests record `customer_approval_requested` audit evidence.

Protected customer changes cannot take effect without an approved workflow. Archive requests are blocked with `customer_approval_required` until an approved `archive` workflow exists for the customer. The same approval type contract governs credit limit changes, payment term changes, rate changes, billing rule changes, merge, and blocked status removal.

This feature adds no IBM deployment route, external publication route, or STLoads mutation path. Run `scripts/customers-approval-workflows-check.ps1` after changing approval workflow storage, validation, inspector rendering, route documentation, protected-change gating, audit behavior, or rollback classification.
