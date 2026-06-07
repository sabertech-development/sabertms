# Carriers Release Blockers

Carriers cannot be released while any blocker in this checklist is open. This checklist is the production source of truth for carrier release signoff and must stay current as carrier tasks are completed. Document blockers in a production checklist and require signoff before deploy.

## Blocker Matrix

| Blocker | Owner | Release is blocked when | Required evidence | Signoff |
| --- | --- | --- | --- | --- |
| Failed tests | Engineering owner | Carrier unit, contract, formatting, smoke, accessibility, browser support, performance, or production readiness checks fail. | Failing command, route or workflow, owner, remediation plan, rerun evidence, and correlation id when available. | Engineering owner |
| Missing route docs | Engineering owner | Any implemented Carriers browser route or API route is missing from `apiroutes.md` with permissions, stable errors, audit requirements, and route dependencies. | Updated `apiroutes.md` entry plus source route reference. | Engineering owner |
| Broken auth | Security owner | Authenticated session, CSRF, idempotency, permission, or stable authorization error behavior fails. | `GET /api/auth/session` result, affected route, status, stable error code, and sanitized correlation evidence. | Security owner |
| Tenant isolation failure | Security owner | Carrier list, detail, contacts, documents, compliance, insurance, lanes, import, export, merge, audit, or performance route leaks cross-company data. | Company-scope check, attempted cross-company id or filter, stable error, and sanitized correlation evidence. | Security owner |
| Unsafe migrations | Database owner | Carrier migration lacks manifest coverage, rollback classification, restore-point evidence, or schema compatibility review. | Migration manifest, rollback classification, restore-point note, and schema compatibility signoff. | Database owner |
| Demo data | QA owner | Carrier screens, API responses, imports, exports, performance evidence, or smoke evidence contain demo records, placeholder rows, or fake fallback rows. | Affected route, row count, no-placeholder rerun evidence, and owner remediation note. | QA owner |
| Missing audit | Compliance owner | Carrier create, update, contact, document, compliance, insurance, authority, lane, rate, onboarding, approval, block, restore, import, export, duplicate review, merge, or claims action lacks audit evidence. | Route, actor, company-safe label, before/after state where allowed, reason, idempotency key when applicable, and correlation id. | Compliance owner |
| Broken permissions | Security owner | Carrier controls, API routes, rate fields, tax fields, banking fields, risk notes, export, merge, restore, block, onboarding, compliance, insurance, or profile actions ignore permissions. | Permission matrix row, visible control state, API status, stable error, and redaction evidence. | Security owner |
| Broken export redaction | Finance owner | Carrier export, detail, rates, tax, banking, risk-note, claim, or performance evidence exposes restricted values without permission. | Permission set, redacted-field list, export route, row count, and no restricted values in sanitized evidence. | Finance owner |
| Broken assignment eligibility | Dispatch owner | Carrier assignment eligibility allows blocked, compliance-hold, insurance-hold, unapproved, inactive, do-not-use, or setup-incomplete carrier assignment without approved override evidence. | Carrier id, assignment state, blocker list, related status/compliance/insurance/authority/onboarding evidence, override evidence when allowed, route, and correlation id. | Dispatch owner |
| Failed smoke checks | QA owner | Post-deploy smoke fails authenticated session, carrier list, carrier detail, contacts, compliance, insurance, documents, lanes, onboarding, performance, or permission-gated restricted field checks. | `scripts/carriers-post-deploy-smoke.ps1` result, failed check key, route, status, role, redaction state, and correlation evidence. | QA owner |

## Signoff Rules

- Release requires engineering owner, security owner, database owner, compliance owner, finance owner, dispatch owner, and QA owner signoff before deploy.
- Signoff evidence must be sanitized and must not include credentials, session cookies, bearer tokens, unrestricted contact values, rate values, tax identifiers, banking values, risk notes, raw export bodies, SQL stack traces, database URLs, or authorization headers.
- Any blocker reopened after signoff invalidates the release decision until the owning signoff role records fresh rerun evidence.
- Keep blockers current as carrier tasks are completed. This checklist must be updated whenever carrier routes, permissions, migrations, audit requirements, export redaction, assignment eligibility, smoke checks, or completed `carriers.md` release tasks change.

## Local Gate

Run `scripts/carriers-release-blockers-check.ps1` before release signoff. The gate verifies this checklist, `apiroutes.md`, and the frontend `carrier_release_blockers` contract include the required blocker set and release signoff rules.
