# Customer Master Data Governance

Customer master data governance is stored in `customer_master_data_governance` through `backend/migrations/0195_customer_master_data_governance.sql`.

## Route Contract

- `GET /api/customers/:id` surfaces `master_data_governance` in the customer detail envelope.
- `GET /api/customers/:id/master-data-governance` returns the customer source of truth, data steward, accountable owner, governed fields, approval requirement, linked approval workflow id, and last decision state.
- `PUT /api/customers/:id/master-data-governance` upserts the governance record with CSRF, idempotency, company scope, stable validation errors, and `customer_master_data_governance_update` audit evidence.

## Governance Rules

- Source of truth, data steward, and accountable owner are required.
- Governed fields are normalized to supported customer profile fields and duplicates are removed.
- Governed customer profile field changes return `customer_governance_approval_required` when approval is required and no approved `master_data_governance` approval workflow is effective.
- Governance decision state is limited to `pending`, `approved`, `rejected`, and `waived`.
- Audit evidence records source of truth, steward, owner, governed fields, approval requirement, linked approval workflow, decision state, decision actor, and decision reason.

## Verification

Run `scripts/customers-master-data-governance-check.ps1` after changes to governance routes, validation, migration, route docs, rollback classification, or inspector rendering.

This adds no IBM deployment route, external publication route, or STLoads mutation path.
