# Customer Performance Dashboard

The customer performance dashboard is a compact Customers inspector section rendered from the existing `GET /api/customers/:id` detail response. It adds no backend route and does not call IBM, external publication, or STLoads paths.

Dashboard widgets cover volume, revenue, margin, service level, open issues, open tasks, disputes, claims, tender performance, and document compliance. Each metric links to source records already present in the inspector: scorecard, service failures, risk, tasks, invoice disputes, claims, tenders, and documents.

Revenue and margin are financial fields. The API owns redaction through `financial_restricted`; unpermissioned operators see `Restricted` for both dashboard widgets and scorecard values. Permissioned operators see `revenue_amount` and `margin_pct` from the customer scorecard.

Source rules:
- Volume, revenue, margin, tender performance, and period context come from `scorecard`.
- Service level links to service failures and uses scorecard service SLA.
- Open issues summarize open claims, invoice disputes, service failures, data quality issues, and risk flags.
- Open tasks use `task_summary.open`.
- Disputes and claims count non-terminal source rows.
- Document compliance links to document requirements and compliance records.

Run `scripts/customers-performance-dashboard-check.ps1` after changing dashboard rendering, scorecard revenue visibility, customer route docs, or task tracking.
