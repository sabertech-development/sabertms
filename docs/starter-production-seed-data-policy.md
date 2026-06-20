# Starter Production Seed Data Policy

Starter TMS production tenants must use real company-scoped data only. The production application must never insert, display, or depend on demo rows or fake rows for normal tenants.

## Prohibited Normal-Tenant Data

- demo loads
- fake documents
- fake status rows
- fake push states
- fake tracking events
- fake tasks
- fake billing data

## Policy

- Starter reads must return empty states when no real company data exists.
- Starter-created-load filtering must use the `load_created` source label `Starter TMS /tms`.
- Demo or sample fixtures may exist only in isolated test fixtures, local mocks, or explicitly named demo tenants.
- Production smoke tests must create and clean up only approved test records or run in an approved test tenant.
- Billing, Stripe, STLoads, SAFER/FMCSA, upload, tracking, and observability data must not be faked in production tenants.
- If fake or demo records appear in a normal tenant, treat it as a production blocker and remove the exposure before scope freeze.
