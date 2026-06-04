# Customers Release Blockers

Customers cannot be released while any blocker in this checklist is open. This checklist is the production source of truth for customer release signoff and must stay current as customer tasks are completed. Document blockers in a production checklist and require signoff before deploy.

## Blocker Matrix

| Blocker | Owner | Release is blocked when | Required evidence | Signoff |
| --- | --- | --- | --- | --- |
| Failed tests | Engineering owner | Customer unit, contract, formatting, smoke, accessibility, browser support, or production readiness checks fail. | Failing command, route or workflow, owner, remediation plan, rerun evidence, and correlation id when available. | Engineering owner |
| Missing route docs | Engineering owner | Any implemented Customers browser route or API route is missing from `apiroutes.md` with permissions, stable errors, audit requirements, and route dependencies. | Updated `apiroutes.md` entry plus source route reference. | Engineering owner |
| Broken auth | Security owner | Authenticated session, CSRF, idempotency, permission, or stable authorization error behavior fails. | `GET /api/auth/session` result, affected route, status, stable error code, and sanitized correlation evidence. | Security owner |
| Tenant isolation failure | Security owner | Customer list, detail, contacts, locations, import, export, merge, audit, or profile route leaks cross-company data. | Company-scope check, attempted cross-company id or filter, stable error, and sanitized correlation evidence. | Security owner |
| Unsafe migrations | Database owner | Customer migration lacks manifest coverage, rollback classification, restore-point evidence, or schema compatibility review. | Migration manifest, rollback classification, restore-point note, and schema compatibility signoff. | Database owner |
| Demo data | QA owner | Customer screens, API responses, imports, exports, or smoke evidence contain demo records, placeholder rows, or fake fallback rows. | Affected route, row count, no-placeholder rerun evidence, and owner remediation note. | QA owner |
| Missing audit | Compliance owner | Customer create, update, archive, restore, import, export, merge, credit, billing, or EDI/API profile action lacks audit evidence. | Route, actor, company-safe label, before/after state where allowed, reason, and correlation id. | Compliance owner |
| Broken permissions | Security owner | Customer controls, API routes, billing fields, credit fields, export, merge, archive, restore, or profile actions ignore permissions. | Permission matrix row, visible control state, API status, stable error, and redaction evidence. | Security owner |
| Broken export redaction | Finance owner | Customer export, detail, billing, or credit evidence exposes restricted financial, billing, or credit values without permission. | Permission set, redacted-field list, export route, row count, and no restricted values in sanitized evidence. | Finance owner |
| Failed smoke checks | QA owner | Post-deploy smoke fails authenticated session, customer list, customer detail, contacts and locations, or permission-gated billing and credit checks. | `scripts/customers-post-deploy-smoke.ps1` result, failed check key, route, status, role, and correlation evidence. | QA owner |

## Signoff Rules

- Release requires engineering owner, security owner, database owner, compliance owner, finance owner, and QA owner signoff before deploy.
- Signoff evidence must be sanitized and must not include credentials, session cookies, bearer tokens, unrestricted contact values, financial values, credit values, raw export bodies, SQL stack traces, database URLs, or authorization headers.
- Any blocker reopened after signoff invalidates the release decision until the owning signoff role records fresh rerun evidence.
- Keep blockers current as customer tasks are completed. This checklist must be updated whenever customer routes, permissions, migrations, audit requirements, export redaction, smoke checks, or completed `customers.md` release tasks change.

## Local Gate

Run `scripts/customers-release-blockers-check.ps1` before release signoff. The gate verifies this checklist, `apiroutes.md`, and the frontend `customer_release_blockers` contract include the required blocker set and release signoff rules.
