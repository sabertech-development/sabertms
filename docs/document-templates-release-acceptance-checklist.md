# Document Templates release acceptance checklist

This checklist is the production-ready gate for the Doc Templates tab and its API surface. The release is release blocked until every required gate is verified with current evidence from the target release branch and production-like environment.

## Scope

- Browser route: `/document-templates`
- API route family: `/api/document-templates`
- Covered workflows: library, editor, validation, preview, PDF generation, DOCX export, generation queue, permissions, approval, publish/archive/retire, branding, admin settings, usage history, required document mappings, default assignments, package import/export, rollback, cloning, attachment bundles, observability, and external-send/email-body policy.
- Evidence must use real company-scoped records or approved test-company records. Demo templates, placeholder rows, fabricated load data, browser-invented documents, fake audit rows, and screenshots without route evidence cannot satisfy acceptance.

## Required Gates

| Gate | Required acceptance evidence | Release blocker |
| --- | --- | --- |
| route docs | `apiroutes.md` documents every Doc Templates browser and API route, request/response contract, stable errors, permissions, audit behavior, and no-rendered-content rule. | Missing, stale, or contradictory route docs block release. |
| tests | Focused backend and frontend tests pass for changed behavior, plus route-contract and permission tests when shared contracts changed. | Failed, skipped, or stale tests block release. |
| permissions | `document_templates.view`, `create`, `edit`, `approve`, `publish`, `archive`, `generate`, and `admin` gates match the route matrix; admin routes require `document_templates.admin` or `search.admin`. | Any route reachable without the documented permission blocks release. |
| migrations | Required schema migrations, rollback notes, and forward-fix paths are identified; if no migration is needed, the release notes state that explicitly. | Unverified schema impact, missing rollback path, or ambiguous migration ownership blocks release. |
| audit | Mutations write sanitized audit evidence with actor, route, operation, template id or global settings scope, timestamp, changed fields, and correlation id where available. | Missing audit, rendered document contents in audit payloads, or sensitive remittance/credential leakage blocks release. |
| redaction | Restricted merge fields, accounting-only fields, compliance-only fields, credentials, private contacts, and internal-only watermarks are blocked or redacted for external recipients. | Any customer, carrier, driver, accounting, or compliance response exposing unauthorized data blocks release. |
| preview | Preview uses real selected-load data or explicitly marked sample data, reports missing fields with operator-safe labels, and never saves generated document metadata. | Preview that fabricates production evidence, saves documents, or leaks restricted fields blocks release. |
| generation | PDF/DOCX generation validates status, expiration, recipient controls, watermarks, merge data, output validation, performance limits, render failure fallback, immutability, storage policy, usage tracking, and no incomplete-document saves. | Generated metadata without validation, missing immutable/storage evidence, incomplete render saves, or exceeded performance limits block release. |
| approval | Required approval, scheduled review, security review, recipient controls, branding, and deprecation/replacement decisions are enforced before publish or retirement. | Active templates missing required approval/review/branding/security evidence block release. |
| smoke checks | Authenticated browser smoke checks, API route smoke checks, unauthenticated rejection checks, company-scope checks, permission-denial checks, preview/generation/DOCX smoke checks, and audit spot checks are recorded. | Failed or missing smoke checks block release. |

## Smoke Check Script

Run smoke checks with approved non-production credentials or production-approved smoke credentials stored outside the repo. Record environment, tester, company scope, route, expected result, actual result, pass/fail, and evidence link. Do not store passwords, cookies, bearer tokens, document contents, rendered PDFs/DOCX bytes, restricted fields, customer-sensitive notes, or raw remittance details in evidence.

1. Open `/document-templates` as an authenticated operator with `document_templates.view`.
2. Confirm `GET /api/auth/session` returns the expected user and company scope.
3. Confirm `GET /api/document-templates` returns only company-scoped templates.
4. Confirm unauthenticated access to a protected route returns `authentication_required` or the configured sign-in redirect before payload data.
5. Confirm a user without `document_templates.admin` and without `search.admin` cannot read or update `/api/document-templates/settings`.
6. Preview a template against an approved load and verify missing-field and restricted-field messages are operator safe.
7. Generate a PDF for an approved active template and verify metadata, immutable snapshot, storage policy, performance limits, usage/audit evidence, and pending scan state.
8. Export DOCX for an eligible template and verify editable sections, output validation, performance limits, and download audit evidence.
9. Attempt a blocked external recipient or internal-only watermark path and verify the stable error.
10. Verify approval and publish gates reject missing approval, stale branding, missing recipient controls, overdue scheduled review, and required security review gaps.

## Signoff

Required signoffs before production release:

- Engineering: tests, route docs, API contracts, redaction, generation, audit, migrations, rollback/forward-fix, and smoke evidence reviewed.
- Operations: smoke credentials, monitoring, incident rollback path, storage/retention behavior, and post-release checks reviewed.
- Security/compliance: restricted fields, audit payloads, permissions, admin settings, retention, and external-send controls reviewed.
- Business owner: operator workflow, approval workflow, generated-document expectations, accepted deferrals, and release risk reviewed.

The Doc Templates release remains release blocked when any required gate fails, signoff is missing, smoke evidence is stale, route docs are stale, tests are failing, migrations are unverified, audit or redaction is incomplete, preview/generation behavior is unsafe, approval gates can be bypassed, or production evidence relies on demo/fabricated data.
