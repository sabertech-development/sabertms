# Shippers Release Blockers

This checklist defines the Shippers production release stop conditions. A blocker must remain visible in release documentation until explicit resolution, rerun evidence, and owner signoff are recorded.

## Blocking Conditions

| Blocker | Owner | Signoff | Required evidence |
| --- | --- | --- | --- |
| failed tests | engineering owner | engineering owner | Failed command, affected route or workflow, remediation, and rerun evidence. |
| missing route docs | engineering owner | engineering owner | `apiroutes.md` entry with implemented Shipper browser and API routes, permissions, stable errors, audit requirements, and route dependencies. |
| broken auth | security owner | security owner | `GET /api/auth/session`, permission, CSRF, idempotency, stable denial, and sanitized correlation evidence. |
| tenant isolation failure | security owner | security owner | Company-scoped list, detail, child route, import, export, merge, audit, and guessed-id denial evidence. |
| unsafe migrations | database owner | database owner | Migration manifest, rollback or forward-fix classification, restore-point note, and schema compatibility review. |
| demo data | QA owner | QA owner | No demo records, no placeholder records, no fake fallback rows, and post-deploy smoke evidence. |
| missing audit | compliance owner | compliance owner | `search_audit_log` and `shipper_audit_events` evidence for Shipper mutations, imports, exports, workflow actions, duplicate review, merge, block, restore, and rule changes. |
| broken permissions | security owner | security owner | Permission matrix evidence, hidden or disabled controls, stable backend denial, redaction evidence, and no restricted instruction leakage. |
| broken export redaction | finance owner | finance owner | Export route evidence showing restricted instructions, credential references, rates, margin, private notes, and sensitive contact values are removed or redacted when permission is missing. |
| invalid pickup rule behavior | dispatch owner | dispatch owner and warehouse owner | Pickup rule, appointment rule, access rule, commodity rule, document requirement, load default, warehouse owner, and route-backed correction evidence. |
| failed smoke checks | QA owner | QA owner | `scripts/shippers-post-deploy-smoke.ps1` output, failed check key if any, route, status, role, redaction state, and sanitized correlation evidence. |

## Checklist Requirements

- Document blockers in a production checklist.
- Require signoff before deploy from engineering owner, security owner, database owner, compliance owner, finance owner, dispatch owner, warehouse owner, and QA owner where applicable.
- Block release on failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, invalid pickup rule behavior, or failed smoke checks.
- Block release when Shipper route documentation omits `/shippers`, `GET /api/auth/session`, Shipper list/detail routes, child workflow routes, import/export routes, permission gates, stable errors, audit requirements, or route dependencies.
- Block release when `scripts/shippers-release-blockers-check.ps1`, `scripts/shippers-post-deploy-smoke.ps1`, route inventory checks, or focused Shipper contract tests fail.
- The blocker list must stay current as shipper tasks are completed and as Shipper routes, permissions, migrations, audit behavior, pickup rule behavior, export redaction, and smoke checks change.

## Evidence Hygiene

Record only sanitized status, route, owner, role, permission, result count, blocker key, remediation, rerun command, and correlation id evidence. Do not store credentials, cookies, bearer values, restricted instruction values, credential reference values, contact details, financial values, database URLs, raw SQL errors, stack traces, or cross-company identifiers in release evidence.

## Route Awareness

The checklist applies to browser route `/shippers`, `GET /api/auth/session`, and the complete Shipper API route inventory documented in `apiroutes.md`. Missing route coverage is itself a production blocker.
