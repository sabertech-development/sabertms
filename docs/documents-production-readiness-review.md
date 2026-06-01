# Documents production readiness review

This review is the release gate for the Saber TMS Documents tab. It adds no runtime route and must be completed before the Documents workflow is considered production ready.

## Route coverage

Readiness evidence must cover these route families:

- `GET /api/documents`
- `POST /api/documents`
- `POST /api/documents/email/ingest`
- `POST /api/documents/stloads/sync`
- `POST /api/documents/billing/handoff`
- `POST /api/documents/compliance/handoff`
- `POST /api/documents/observability/events`
- `POST /api/documents/export`
- `POST /api/documents/bulk`
- `POST /api/documents/packages`
- `POST /api/documents/packages/:package_id/download`
- `GET /api/documents/:id`
- `GET /api/documents/:id/preview`
- `POST /api/documents/:id/download`
- `POST /api/documents/:id/share`
- `GET /api/documents/:id/audit`
- `GET /api/documents/:id/retention`
- `POST /api/documents/:id/retention`
- `GET /api/documents/:id/legal-hold`
- `PUT /api/documents/:id/legal-hold`
- `GET /api/documents/:id/versions`
- `POST /api/documents/:id/versions`
- `POST /api/documents/:id/archive`
- `POST /api/documents/:id/delete`
- `POST /api/documents/:id/restore`
- `POST /api/documents/:id/purge`

## Evidence checklist

The release is release blocked until every item below has fresh evidence:

- Route docs: `apiroutes.md` lists every Documents route, stable error, permission, audit operation, and migration impact.
- Tests: focused backend tests pass for changed document behavior, and known unrelated failures are documented with owners.
- Permissions: read, upload, preview, download, approve, reject, archive, delete, restore, purge, OCR, link, export, share, and admin routes deny unauthorized users.
- Migrations: document migrations are ordered, reversible by forward-fix or documented rollback, and do not break tenant isolation.
- Audit: every upload, review, download, preview, share, package, split, merge, request, correction, retention, legal hold, purge, export, observability, and lifecycle action writes sanitized audit evidence.
- Storage: immutable original object keys, derived version keys, bucket, encryption, signed URL policy, and tenant-scoped object keys are verified.
- Scan: pending, failed, infected, unknown, and clean scan states gate preview, download, share, package, handoff, export, and review controls.
- OCR: extraction status, redacted text, failure reason, and OCR audit evidence are verified.
- Retention: retention class, retention-until date, purge eligibility, retention-blocked statuses, and cleanup impact are verified.
- Legal hold: active holds block destructive lifecycle actions, export, purge, and external release until release evidence exists.
- Preview: preview metadata never fabricates file bytes and blocks unsupported, unsafe, or non-clean files.
- Download: download intent uses scoped signed URL metadata, redaction, watermark, audit, and retention/legal-hold gates.
- Smoke checks: authenticated `/documents` browser load, session hydration, document list, selected inspector, preview, download intent, request flow, export metadata, and unauthenticated rejection are verified in an approved environment.

## Signoff

Required signoff before release:

- Engineering signoff: tests, route docs, migration order, storage contract, audit evidence, and known residual risks.
- Operations signoff: smoke checks, monitoring, observability events, alert thresholds, rollback or forward-fix path, and incident owner coverage.
- Security signoff: permission gates, company scope, signed URL scope, redaction, legal hold, retention, and sensitive audit sanitization.
- Business signoff: accepted workflow behavior, release scope, support readiness, and explicit approval of any documented deferrals.

## Stop conditions

Release remains release blocked when any of these are true:

- Any required route is missing from `apiroutes.md`.
- Tests or smoke checks are stale, missing, or failing without an accepted unrelated-failure owner.
- Company scope, permission, redaction, signed URL, retention, legal hold, audit, or migration evidence is missing.
- A route fabricates document bytes, placeholder records, demo rows, or unverified storage state.
- Any signoff is absent, stale, or lacks route evidence.
