# Load Boards Risk Labels

Document: `docs/loadboards-risk-labels.md`

Load Boards risk labels classify remaining production work before release signoff. This adds no backend route.

## Required Labels

- `risk: security`
- `risk: financial`
- `risk: compliance`
- `risk: data exposure`
- `risk: external provider`
- `risk: migration`
- `risk: production deploy`
- `risk: operator workflow`

## Verification Rules

1. Security, compliance, and data exposure risks require permission, company-scope, redaction, and audit evidence.
2. Financial risk requires rate, margin, customer contract, and restricted-field evidence before public board action.
3. External provider risk requires STLoads outage, retry, recovery, and no-direct-database-write evidence.
4. Migration risk requires rollback notes and tenant isolation evidence before route use.
5. Production deploy risk requires Code Engine smoke evidence, rollback owner, and route ledger coverage.
6. Operator workflow risk requires plain English copy, no demo data, and dispatcher acceptance evidence.

Every remaining `loadboards.md` task must include a visible `[risks: ...]` label before it can be marked complete.

This is governance only. It changes no request routing, persistence, permissions, middleware, database schema, frontend behavior, or STLoads behavior.

STLoads remains the load board of record.
