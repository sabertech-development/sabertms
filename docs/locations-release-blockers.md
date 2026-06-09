# Locations Release Blockers

This checklist defines the Locations production release stop conditions. A blocker must remain visible in release documentation until explicit resolution, rerun evidence, and owner signoff are recorded.

## Blocking Conditions

| Blocker | Owner | Signoff | Required evidence |
| --- | --- | --- | --- |
| failed tests | engineering owner | engineering owner | Failed command, affected route or workflow, remediation, and rerun evidence. |
| missing route docs | engineering owner | engineering owner | `apiroutes.md` entry with implemented Location browser and API routes, request fields, response fields, permissions, stable errors, audit requirements, and route dependencies. |
| broken auth | security owner | security owner | `GET /api/auth/session`, permission, CSRF, idempotency, stable denial, and sanitized correlation evidence. |
| tenant isolation failure | security owner | security owner | Company-scoped list, detail, child route, import, export, merge, audit, and guessed-id denial evidence. |
| unsafe migrations | database owner | database owner | Migration manifest, rollback or forward-fix classification, restore-point note, query-plan impact, and schema compatibility review. |
| demo data | QA owner | QA owner | No demo records, no placeholder records, no fake fallback rows, and post-deploy smoke evidence. |
| missing audit | compliance owner | compliance owner | `search_audit_log`, Location audit, and idempotency evidence for Location mutations, imports, exports, workflow actions, duplicate review, merge, block, restore, geocode, geofence, link, contact, hours, appointment, access, document, and restricted-instruction changes. |
| broken permissions | security owner | security owner | Permission matrix evidence, hidden or disabled controls, stable backend denial, redaction evidence, no restricted instruction leakage, and no precise coordinate leakage. |
| broken export redaction | finance owner | finance owner | Export route evidence showing restricted instructions, precise coordinates, gate/security fields, credential references, private notes, contact values, margin, and cost are removed or redacted when permission is missing. |
| invalid geocode behavior | integration owner | integration owner and operations owner | Address correction, geocode, timezone, coordinate permission, geofence confidence, provider failure, manual review, and route-backed correction evidence. |
| failed smoke checks | QA owner | QA owner | `scripts/locations-post-deploy-smoke.ps1` output, failed check key if any, route, status, role, redaction state, and sanitized correlation evidence. |

## Checklist Requirements

- Document blockers in a production checklist.
- Require signoff before deploy from engineering owner, security owner, database owner, compliance owner, finance owner, integration owner, operations owner, and QA owner where applicable.
- Block release on failed tests, missing route docs, broken auth, tenant isolation failure, unsafe migrations, demo data, missing audit, broken permissions, broken export redaction, invalid geocode behavior, or failed smoke checks.
- Block release when Location route documentation omits `/locations`, `GET /api/auth/session`, Location list/detail routes, child workflow routes, import/export routes, geocode routes, geofence routes, permission gates, stable errors, audit requirements, or route dependencies.
- Block release when `scripts/locations-release-blockers-check.ps1`, `scripts/locations-post-deploy-smoke.ps1`, route inventory checks, or focused Location contract checks fail.
- The blocker list must stay current as location tasks are completed and as Location routes, permissions, migrations, audit behavior, geocode behavior, export redaction, and smoke checks change.

## Evidence Hygiene

Record only sanitized status, route, owner, role, permission, result count, blocker key, remediation, rerun command, redaction state, and correlation id evidence. Do not store credentials, cookies, bearer values, restricted instruction values, precise coordinates, raw contact values, provider payloads, private notes, financial values, database URLs, raw SQL errors, stack traces, or cross-company identifiers in release evidence.

## Route Awareness

The checklist applies to browser route `/locations`, `GET /api/auth/session`, and the complete 51-route Location API inventory documented in `apiroutes.md`. Missing route coverage is itself a production blocker.

The complete Location API inventory for this blocker checklist is: `GET /api/locations?q={query}&limit={limit}`, `POST /api/locations`, `GET /api/locations/export`, `POST /api/locations/import`, `POST /api/locations/import/validate`, `GET /api/locations/:id`, `PATCH /api/locations/:id`, `PATCH /api/locations/:id/address-correction`, `POST /api/locations/:id/geocode`, `POST /api/locations/:id/timezone`, `GET /api/locations/:id/risk-flags`, `GET /api/locations/:id/data-quality`, `GET /api/locations/:id/block`, `POST /api/locations/:id/block`, `POST /api/locations/:id/block/restore`, `GET /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review`, `POST /api/locations/:id/needs-review/complete`, `GET /api/locations/:id/archive`, `POST /api/locations/:id/archive`, `POST /api/locations/:id/archive/restore`, `GET /api/locations/:id/tasks`, `POST /api/locations/:id/tasks`, `GET /api/locations/:id/duplicate-candidates`, `POST /api/locations/:id/duplicate-review`, `POST /api/locations/:id/merge`, `GET /api/locations/:id/customers`, `PUT /api/locations/:id/customers`, `GET /api/locations/:id/carriers`, `PUT /api/locations/:id/carriers`, `GET /api/locations/:id/load-history`, `GET /api/locations/:id/open-loads`, `GET /api/locations/:id/documents`, `PUT /api/locations/:id/documents`, `GET /api/locations/:id/instructions`, `PUT /api/locations/:id/instructions`, `GET /api/locations/:id/contacts`, `POST /api/locations/:id/contacts`, `PATCH /api/locations/:id/contacts/:contact_id`, `GET /api/locations/:id/hours`, `PUT /api/locations/:id/hours`, `GET /api/locations/:id/calendar`, `PUT /api/locations/:id/calendar`, `GET /api/locations/:id/appointment-rules`, `PUT /api/locations/:id/appointment-rules`, `GET /api/locations/:id/access-rules`, `PUT /api/locations/:id/access-rules`, `GET /api/locations/:id/geofence`, `PUT /api/locations/:id/geofence`, `GET /api/locations/:id/restricted-instructions`, and `PUT /api/locations/:id/restricted-instructions`.
