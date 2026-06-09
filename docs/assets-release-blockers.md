# Assets Release Blockers

Assets cannot be released while any blocker in this checklist is open. This checklist is the production source of truth for asset release signoff and must stay current as asset tasks are completed. Document blockers in a production checklist and require signoff before deploy.

## Blocker Matrix

| Blocker | Owner | Release is blocked when | Required evidence | Signoff |
| --- | --- | --- | --- | --- |
| Failed tests | Engineering owner | Asset unit, contract, formatting, smoke, accessibility, browser support, performance, route documentation, migration, or production readiness checks fail. | Failing command, route or workflow, owner, remediation plan, rerun evidence, and correlation id when available. | Engineering owner |
| Missing route docs | Engineering owner | Any implemented Assets browser route or API route is missing from `apiroutes.md` with permissions, stable errors, audit requirements, and route dependencies. | Updated `apiroutes.md` entry plus source route reference for every Assets browser and API route. | Engineering owner |
| Broken auth | Security owner | Authenticated session, company scope, CSRF, idempotency, permission, or stable authorization error behavior fails for any Assets route. | `GET /api/auth/session` result, affected route, status, stable error code, CSRF/idempotency state where applicable, and sanitized correlation evidence. | Security owner |
| Tenant isolation failure | Security owner | Asset list, detail, assignment, maintenance, compliance, document, telematics, location-history, utilization, cost, import, export, audit, duplicate, or hold route leaks cross-company data. | Company-scope check, attempted cross-company Asset id or filter, stable not-found or denied error, and sanitized correlation evidence. | Security owner |
| Unsafe migrations | Database owner | Asset migration lacks manifest coverage, rollback classification, restore-point evidence, schema compatibility review, tenant-scope indexes, or route impact notes. | Migration manifest, rollback classification, restore-point note, schema compatibility signoff, affected route list, and tenant isolation verification. | Database owner |
| Demo data | QA owner | Assets screens, API responses, imports, exports, smoke evidence, runbook evidence, or performance evidence contain demo records, placeholder rows, fake fallback rows, or fabricated telematics/location data. | Affected route, row count, no-placeholder rerun evidence, no-fabricated-location evidence, and owner remediation note. | QA owner |
| Missing audit | Compliance owner | Asset create, update, import, export, duplicate review, assignment, maintenance, compliance, document, tracking-provider, location-history, cost, hold, retirement, restore, inspection, out-of-service, or alert-sync action lacks audit evidence. | Route, operation, actor, company-safe label, Asset id when available, changed fields, reason, idempotency key when applicable, redacted before/after state, and correlation id. | Compliance owner |
| Broken permissions | Security owner | Asset browser controls or API routes ignore read, create, update, assign, maintenance, compliance, document, telematics, cost, precise-location, export, retire, admin, or search-admin permissions. | Permission matrix row, visible control state, API status, stable error, denied-action evidence, and redaction evidence for cost, precise location, sensitive document, and provider values. | Security owner |
| Broken export redaction | Finance owner | Asset export, detail, utilization, cost, document, telematics, location-history, or smoke evidence exposes restricted cost, revenue, margin, precise location, sensitive document, raw provider, credential, or audit values without permission. | Permission set, redacted-field list, export route, row count, active filters, audit id, and proof that sanitized evidence contains no restricted values. | Finance owner |
| Failed assignment validation | Dispatch owner | Asset assignment validation allows maintenance-held, compliance-held, dispatch-held, retired, out-of-service, setup-incomplete, incompatible, duplicate-active, or cross-company Asset assignment without approved override evidence. | Asset id, target type, target id, assignment state, blocker list, hold/setup evidence, route, status, stable error code, idempotency key, and correlation id. | Dispatch owner |
| Failed smoke checks | QA owner | Post-deploy smoke fails authenticated session, Asset list, Asset detail, assignments, maintenance, compliance, documents, telematics, permission-gated cost fields, permission-gated precise location fields, or credential-reference checks. | `scripts/assets-post-deploy-smoke.ps1` result, failed check key, route, browser route, status, role, redaction state, owner, and correlation evidence. | QA owner |

## Signoff Rules

- Release requires engineering owner, security owner, database owner, compliance owner, finance owner, dispatch owner, and QA owner signoff before deploy.
- Signoff evidence must be sanitized and must not include credentials, session cookies, bearer tokens, unrestricted cost values, precise location values, provider payloads, sensitive document values, raw export bodies, SQL stack traces, database URLs, or authorization headers.
- Any blocker reopened after signoff invalidates the release decision until the owning signoff role records fresh rerun evidence.
- Keep blockers current as asset tasks are completed. This checklist must be updated whenever asset routes, permissions, migrations, audit requirements, export redaction, assignment validation, smoke checks, or completed `assets.md` release tasks change.

## Local Gate

Run `scripts/assets-release-blockers-check.ps1` before release signoff. The gate verifies this checklist, `apiroutes.md`, and the backend `asset_release_blockers` contract include the required blocker set and release signoff rules.
