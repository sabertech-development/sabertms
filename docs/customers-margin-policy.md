# Customer Margin Policy

Customer margin policy is implemented as a tenant-scoped customer child resource backed by `backend/migrations/0204_customer_margin_policies.sql`.

The policy stores `minimum_margin_pct`, `approval_threshold_amount`, `exception_approver`, `effective_date`, `expiration_date`, `new_load_enforcement`, `pricing_workflow_required`, `pricing_review_queue`, and notes. Margin policy financial fields are restricted and require `customers.rates.read`, `customers.admin`, or `search.admin`.

Routes:

| Route | Purpose |
| --- | --- |
| `GET /api/customers/:id/margin-policy` | Returns the customer's margin policy with restricted values redacted when the user lacks rate-field permission. |
| `PUT /api/customers/:id/margin-policy` | Upserts the customer margin policy, validates approval thresholds and effective dates, and audits margin exception controls. |

`PUT /api/customers/:id/margin-policy` requires CSRF `customers.v1`, `idempotency-key`, and rate-field permission. Stable validation errors include `missing_customer_margin_policy_approver`, `invalid_customer_margin_policy_margin`, `invalid_customer_margin_policy_threshold`, `invalid_customer_margin_policy_date_range`, and `invalid_customer_task_queue`.

The policy links to New Load and pricing workflows through `new_load_enforcement`, `pricing_workflow_required`, `pricing_review_queue`, and `customer_margin_policy_requires_pricing_approval`. New Load route `POST /api/loadboard/loads` and pricing-review workflow `POST /api/loadboard/loads/tenders/:tender_id/pricing-review` must treat a below-policy margin as requiring approval before production release.

Segment and relationship role features do not bypass margin policy. Margin exception changes audit `customer_margin_policy_update` with before/after policy snapshots, approval threshold, exception approver, New Load enforcement, pricing workflow requirement, pricing review queue, actor, company, customer id, correlation id, and idempotency key.

Verification:

- `powershell -ExecutionPolicy Bypass -File scripts/customers-margin-policy-check.ps1`
- `powershell -ExecutionPolicy Bypass -File scripts/customers-route-documentation-check.ps1`

This adds no IBM deployment route, STLoads publication route, external customer mutation route, or build/deploy requirement.
