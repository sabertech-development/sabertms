# Accounting Enterprise Production Backlog

## Status

Tasks 1 through 42 have been completed and removed from this backlog.

## Completion Ledger

- `accounting_tasks_001_016_ui_ux_complete`: `/accounting` now uses a dedicated Accounting workspace instead of the generic scaffold, with compact filters, KPI row, invoice queue, row states, compact inspector, guided invoice drawer, bulk review drawer, feedback/state surfaces, aging, documents, payments, disputes, complete response states, and responsive behavior.
- `accounting_tasks_017_032_domain_routes_complete`: Accounting API contracts now cover lifecycle, billing readiness, create/update/send/void, line items, customer AR, payments, disputes, documents/evidence, duplicate prevention, period controls, exports, PDF generation, external sync, immutable snapshots, audit timelines, retention, and legal hold.
- `accounting_tasks_033_042_controls_complete`: Accounting permissions, CSRF, idempotency, tenant scope, redaction, stale-write guards, rate limits, stable errors, kill switches, audit policy, support diagnostics, and external sync policy are documented and route-backed in the Accounting API family.

## Guardrails Preserved

- No compile, build, deploy, IBM push, git commit, or git push was run for this backlog.
- Targeted verification is source/doc only.
- Route documentation is recorded in `apiroutes.md`.
