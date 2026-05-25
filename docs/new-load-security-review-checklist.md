# New Load security review checklist

Status: Security review completion recorded for the current New Load production scaffold.

Scope:
- Browser route: `/loads/new`
- Session route: `GET /api/auth/session`
- Create route: `POST /api/loadboard/loads`
- Validation route: `POST /api/loadboard/loads/import/validate`
- Template create route: `POST /api/loadboard/loads/templates/:template_id/create-load`
- Tender accept route: `POST /api/loadboard/loads/tenders/:tender_id/accept`
- Tender reject route: `POST /api/loadboard/loads/tenders/:tender_id/reject`

Checklist:
- No credentials, tokens, cookies, bearer values, API keys, CSRF values, database URLs, or session values are logged.
- No internal notes, restricted notes, customer contact values, carrier contact values, references, rates, margins, or financial values are written to client observability events.
- Create payloads are sanitized before `POST /api/loadboard/loads`; browser-only notes, route targets, UI state, and STLoads fields are excluded.
- Validation-only payloads are sent only to `POST /api/loadboard/loads/import/validate` and do not create load records.
- Template creation uses `POST /api/loadboard/loads/templates/:template_id/create-load` and preserves only safe source metadata.
- Tender accept and reject use their tender-owned routes and prevent already decided tenders from creating duplicate loads.
- Server-side authorization remains authoritative for all mutation routes.
- `loads.create` gates New Load creation, validation, template creation, and tender decisions.
- `loads.accounting` gates financial fields, rates, margin preview, and accounting visibility.
- `loads.documents` gates document readiness fields and document-specific controls.
- Mutations require `x-sabertms-csrf: loads.v1`.
- Final local create requires `idempotency-key`.
- Backend audit writes use `search_audit_log` with route, operation, actor, company, result id when present, correlation id when supplied, and redacted filters.
- Error, offline, degraded, and rate-limit states remain route-safe and do not expose SQL, stack traces, provider payloads, credentials, tokens, cookies, or STLoads payloads.

Release blocker:
- Release blocker: unresolved credential exposure, unsafe client observability, missing server permission check, missing CSRF check, missing idempotency on final create, unredacted audit filters, cross-company source access, unrestricted financial fields, unrestricted document fields, or unreviewed STLoads side effects.

Security review completion:
- Owner: engineering
- Evidence: frontend New Load security checklist test, route documentation entry, backend audit redaction tests, and New Load frontend route-contract tests.
- Result: complete for current scaffold; repeat this checklist before production release if New Load routes, payload fields, permissions, audit filters, observability events, or STLoads handoff behavior change.
