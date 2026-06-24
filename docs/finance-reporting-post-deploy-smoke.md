# Finance Reporting Post-Deploy Smoke

This runbook verifies the deployed `/reporting` workspace and Reporting API with a real company-scoped smoke account. Use environment-provided credentials only; never write credentials, cookies, tokens, exported private data, or raw report bodies into the repository.

## Command

Static contract check:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/finance-reporting-post-deploy-smoke.ps1
```

Approved live smoke:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/finance-reporting-post-deploy-smoke.ps1 -Live
```

## Environment

- `FINANCE_REPORTING_SMOKE_BASE_URL`: deployed base URL.
- `FINANCE_REPORTING_SMOKE_EMAIL`: smoke user email.
- `FINANCE_REPORTING_SMOKE_PASSWORD`: smoke user password.
- Optional `FINANCE_REPORTING_SMOKE_EXPECT_COMPANY`: expected company scope.
- Optional `FINANCE_REPORTING_SMOKE_REPORT_KEY`: safe report key, default `audit_activity`.
- Optional `FINANCE_REPORTING_SMOKE_DATE_FROM`: date range start, default is seven days before current UTC date.
- Optional `FINANCE_REPORTING_SMOKE_DATE_TO`: date range end, default is current UTC date.

## Route Coverage

- Browser route `/reporting`.
- Auth route `GET /api/auth/session`.
- Catalog route `GET /api/finance/reports`.
- Detail route `GET /api/finance/reports/:report_key`.
- Run route `POST /api/finance/reports/:report_key/run`.
- Run detail route `GET /api/finance/reports/runs/:run_id`.
- Export route `GET /api/finance/reports/runs/:run_id/export?format=csv`.

## Live Smoke Behavior

- Authenticate through `POST /api/auth/login` with the environment-provided smoke credentials.
- Verify `GET /api/auth/session` returns an authenticated user with non-empty company scope.
- Verify `GET /api/finance/reports` returns a safe catalog response.
- Accept allowed permission-gated 403 only when the response body is safe and does not contain SQL, stack traces, provider payloads, credentials, tokens, cookies, authorization headers, raw report bodies, or private finance values.
- Run one safe report only when the authenticated session includes `finance.reporting.run`; otherwise record that run was permission-gated. Report run requests must include CSRF `finance.v1` and an `idempotency-key`.
- Export CSV only when the authenticated session includes `finance.reporting.export` and a run id is available; otherwise record that export was permission-gated.
- Validate CSV export by status and headers only. Do not write the export body to disk.

## Evidence To Record Outside The Repo

- Commit or change identifier.
- Image/deploy id.
- Migration set.
- Smoke role and granted Reporting permissions.
- Company scope.
- Route results for `/reporting`, `GET /api/finance/reports`, `GET /api/finance/reports/:report_key`, `POST /api/finance/reports/:report_key/run`, `GET /api/finance/reports/runs/:run_id`, and `GET /api/finance/reports/runs/:run_id/export`.
- Export result with status, content type, disposition, redaction header, and row-count summary only.
- Redaction state.
- Failures and owner signoff.

## Failure Triage

- Authentication failure: verify the smoke account, password, environment URL, and that the account is active.
- Company-scope failure: block release until the account resolves a non-empty company.
- Catalog failure: inspect Reporting route registration, permissions, database configuration, and stable error payload.
- Run failure: verify `finance.reporting.run`, CSRF `finance.v1`, idempotency key behavior, date range, timeout, row limits, and audit evidence.
- Export failure: verify `finance.reporting.export`, unexpired run status, CSV support, mandatory export audit, and redaction headers.
- Unsafe response: block release for SQL, stack trace, provider payload, credential, token, cookie, authorization header, raw report body, or private finance value leakage.
