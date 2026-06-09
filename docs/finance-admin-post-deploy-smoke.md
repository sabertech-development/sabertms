# Finance and Admin Post-Deploy Smoke

This runbook defines the repeatable post-deploy smoke coverage for implemented Finance and Admin workspaces. It verifies authenticated browser access, core read APIs, permission-safe empty states, export behavior, and route documentation before release signoff.

## Scope

Browser routes covered:

- `/rates`
- `/reporting`
- `/accounting`
- `/factoring`
- `/carrier-payments`
- `/ifta`
- `/fuel`
- `/settings`
- `/integrations`
- `/compliance`
- `/audit`
- `/search-quality`

Core read APIs covered:

- `GET /api/auth/session`
- `GET /api/finance/rates`
- `GET /api/finance/reports`
- `GET /api/finance/accounting`
- `GET /api/finance/factoring`
- `GET /api/finance/carrier-payments`
- `GET /api/finance/ifta`
- `GET /api/finance/fuel`
- `GET /api/admin/settings`
- `GET /api/admin/integrations`
- `GET /api/admin/compliance`
- `GET /api/admin/audit`
- `GET /api/admin/search-quality`

Export smoke checks covered:

- `GET /api/finance/rates/export`
- `GET /api/finance/accounting/export`
- `GET /api/finance/factoring/export`
- `GET /api/finance/carrier-payments/export`
- `GET /api/finance/fuel/export`
- `GET /api/admin/search-quality/export`
- `POST /api/admin/audit/export`
- `POST /api/admin/compliance/evidence/export`

## Credential Policy

Live smoke credentials must use environment-provided credentials only:

- `FINANCE_ADMIN_SMOKE_BASE_URL`
- `FINANCE_ADMIN_SMOKE_EMAIL`
- `FINANCE_ADMIN_SMOKE_PASSWORD`
- `FINANCE_ADMIN_SMOKE_EXPECT_COMPANY` optional
- `FINANCE_ADMIN_SMOKE_BROWSER=1` optional browser-route smoke
- `FINANCE_ADMIN_SMOKE_EXPORTS=1` optional export route smoke

Never store credentials, cookies, bearer tokens, passwords, screenshots with private data, database URLs, provider payloads, margin, cost, private notes, registry secrets, or smoke evidence containing restricted data in the repository.

## Required Checks

1. Authenticated session:
   - `POST /api/auth/login` signs in with the environment-provided smoke account.
   - `GET /api/auth/session` returns `authenticated=true`, a non-empty company scope, and the expected company when `FINANCE_ADMIN_SMOKE_EXPECT_COMPANY` is set.
   - The smoke account may be broad or permission-limited; allowed permission-gated 403 responses must be safe and must not include private rows.

2. Browser route health:
   - Each implemented Finance and Admin browser route returns a page response or safe application shell.
   - The acceptance phrase is no raw route/debug text in normal operator-visible content.
   - The acceptance phrase is no blank page for every implemented Finance and Admin browser route.
   - Pages must not render a blank page, raw route/debug text, stack traces, SQL, credentials, tokens, cookies, database URLs, raw provider payloads, private notes, margin, cost, or demo data.
   - Browser console panic coverage checks for no console panic, failed-resource loops, raw 403 spam, or auth redirect loops where browser automation is enabled.

3. Core read APIs:
   - Every core read API returns either `200`, `204`, or an allowed permission-gated 403.
   - Successful responses must be company-scoped, permission-safe, and production empty when no data exists.
   - Normal company accounts must show no demo data, no placeholder records, and no cross-company rows.

4. Export smoke:
   - Export checks run only when `FINANCE_ADMIN_SMOKE_EXPORTS=1`.
   - Empty exports must return header-only output or a safe empty summary body.
   - Permission-gated exports may return 403, but the response must be operator-safe and must not include private rows, credentials, tokens, cookies, database URLs, provider payloads, private notes, margin, cost, or stack traces.

5. Failure triage:
   - Auth failures: verify `FINANCE_ADMIN_SMOKE_BASE_URL`, credentials, session cookie behavior, and account status.
   - Permission failures: confirm whether the smoke account is intentionally permission-limited; allowed permission-gated 403 responses are acceptable only when safe.
   - Blank pages or console panic: capture sanitized browser console evidence outside the repository and inspect the matching browser route plus read API.
   - Demo or placeholder data: block release unless the account is an explicitly approved demo tenant.
   - Export failures: check permission, CSRF/idempotency requirements for POST exports, and header-only empty output behavior.

## Repeatable Script

Run the static documentation and route gate:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/finance-admin-post-deploy-smoke.ps1
```

Run the live credential-driven smoke after deploy:

```powershell
$env:FINANCE_ADMIN_SMOKE_BASE_URL = "https://example.sabertms.internal"
$env:FINANCE_ADMIN_SMOKE_EMAIL = "<from secret manager>"
$env:FINANCE_ADMIN_SMOKE_PASSWORD = "<from secret manager>"
$env:FINANCE_ADMIN_SMOKE_BROWSER = "1"
$env:FINANCE_ADMIN_SMOKE_EXPORTS = "1"
powershell -ExecutionPolicy Bypass -File scripts/finance-admin-post-deploy-smoke.ps1 -Live
```

The live script uses a PowerShell `WebRequestSession`, signs in with `POST /api/auth/login`, verifies `GET /api/auth/session`, checks the implemented Finance/Admin browser routes and read APIs, and never writes credentials or cookies to the repository.

## Evidence

Release evidence must record command, environment, commit, image or deployment identifier, migration set, smoke account role, route results, browser console panic result where checked, export header-only result, allowed 403 responses, failed checks, and owner signoff. Evidence artifacts must be stored outside the repository and redacted before sharing.
