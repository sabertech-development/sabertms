# Enterprise Production Operations Tasks

This file is planning scope for the Saber TMS Operations tab. Items are not implementation claims unless the repository already has matching code, migrations, tests, or route documentation proving them. Preserve company-scoped backend data, no demo rows in normal tenants, STLoads as the loadboard of record, authenticated Saber sessions, CSRF and idempotency on mutations, route permission checks, stable errors, and audit evidence.

1. [ ] Add Finance and Admin post-deploy smoke coverage before release.
    - Add authenticated smoke checks for every implemented Finance and Admin browser route and core read API using environment-provided credentials only.
    - Smoke checks must verify authenticated session, company scope, permission-safe responses, no demo data in normal accounts, no raw route/debug text, no blank page, no console panic contract where testable, and safe empty states.
    - Add export smoke checks for CSV/XLSX/PDF-capable endpoints using header-only output when no real data exists.
    - Document smoke commands, expected environment variables, allowed permission-gated `403` responses, and failure triage in `apiroutes.md` and the relevant runbook docs.

