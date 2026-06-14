# Dashboard customer priority policy

Task 83 adds customer priority policy evidence to the Dashboard response and browser contract without adding a new route, IBM deployment route, STLoads mutation route, build step, commit, deploy, or git push.

Changed existing routes:
- `GET /api/dashboard` returns additive load fields for `customer_priority_tier`, `customer_sla_minutes`, `customer_priority_score`, `customer_priority_rationale`, `revenue_priority`, `margin_priority`, and `contract_priority`.
- `GET /api/dashboard/loads` follows the same Dashboard load contract when loads are requested as a section.
- `GET /api/dashboard/export` may carry the `customer_priority` query key so export evidence can match the operator-visible Dashboard priority filter.
- `POST /api/dashboard/refresh` preserves priority tiers and customer-specific SLA state when refreshing Dashboard data.
- `GET /api/dashboard/stream` preserves the same customer priority response fields for streamed Dashboard updates.
- `POST /api/dashboard/alert-rules` accepts Dashboard alert policies that target customer-priority work.
- `POST /api/dashboard/alert-rules/evaluate` evaluates customer-priority alert rules with the same permission and redaction rules as the row surface.

Policy behavior:
- Critical, priority, and preferred customer tiers raise Dashboard sort rank, command strip counts, alert state, and escalation severity before normal stale or aging presentation.
- Customer-specific SLA minutes render as plain customer SLA labels on rows and inspector details.
- Unauthorized users see restricted revenue, margin, contract, and priority rationale details as `Restricted`; priority labels and counts remain visible when the row itself is already permitted.
- Dashboard admin or Search admin permissions may view the priority rationale used for escalation and audit review.

Audit and route inventory:
- Priority changes are represented as Dashboard response and alert-policy contract changes on the routes above.
- Route documentation key: `dashboard_customer_priority_policy`.
