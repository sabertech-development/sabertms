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
- `POST /api/documents/subscription-events`
- `POST /api/documents/webhooks/deliveries`
- `GET /api/documents/webhooks/deliveries/:delivery_id`
- `POST /api/documents/imports/legacy`
- `GET /api/documents/imports/legacy/:batch_id`
- `GET /api/documents/intake`
- `GET /api/documents/tags`
- `GET /api/documents/classification-rules`
- `POST /api/documents/classification-rules`
- `GET /api/documents/compliance/validation-rules`
- `POST /api/documents/compliance/validation-rules`
- `POST /api/documents/export`
- `POST /api/documents/bulk`
- `POST /api/documents/packages`
- `POST /api/documents/packages/:package_id/download`
- `POST /api/documents/merge`
- `GET /api/documents/:id`
- `GET /api/documents/:id/preview`
- `GET /api/documents/:id/timeline`
- `GET /api/documents/:id/graph`
- `GET /api/documents/:id/compare`
- `GET /api/documents/:id/photo-metadata`
- `PUT /api/documents/:id/photo-metadata`
- `GET /api/documents/:id/photo-evidence`
- `PUT /api/documents/:id/photo-evidence`
- `GET /api/documents/:id/quality`
- `PUT /api/documents/:id/quality`
- `POST /api/documents/:id/download`
- `POST /api/documents/:id/share`
- `POST /api/documents/:id/split`
- `POST /api/documents/:id/page-operations`
- `GET /api/documents/:id/recognized-codes`
- `POST /api/documents/:id/recognized-codes`
- `POST /api/documents/:id/compliance/validate`
- `GET /api/documents/:id/portal-publications`
- `POST /api/documents/:id/portal-publications`
- `POST /api/documents/:id/portal-publications/:publication_id/unpublish`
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
- `GET /api/documents/:id/tags`
- `PUT /api/documents/:id/tags`
- `POST /api/documents/:id/storage-lifecycle`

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
- Photo metadata/evidence: photo capture metadata, source record, timestamp, optional location handling, location redaction, classification, claim linkage, accessorial linkage, permissions, and audit evidence are verified.
- Split/merge/page operations: split, merge, rotate, reorder, remove, extract, immutable original preservation, required reason, source references, and audit history are verified.
- External share and portal publication: expiration, revocation, recipient scope, watermarking, download limits, restricted document blocks, unsafe document blocks, internal-only note blocks, private contact blocks, provider payload blocks, cross-company blocks, and audit evidence are verified.
- Email ingestion: inbound mailbox metadata, attachment extraction, trusted sender, untrusted sender, spam/unsafe handling, source matching, duplicate detection, safe review state, and ingestion audit are verified.
- Webhook and subscription events: created, uploaded, generated, classified, matched, approved, rejected, expired, published, requested, received, versioned, and archived events are idempotent, tenant-scoped, redacted, correlated, retryable, and failure-safe.
- Retention: retention class, retention-until date, purge eligibility, retention-blocked statuses, and cleanup impact are verified.
- Legal hold: active holds block destructive lifecycle actions, export, purge, and external release until release evidence exists.
- Retention/legal hold/purge/restore: archive, purge approval, restore, legal hold blockers, claim retention, billing retention, compliance retention, customer policy retention, evidence preservation, and audit behavior are verified.
- Preview: preview metadata never fabricates file bytes and blocks unsupported, unsafe, or non-clean files.
- Download: download intent uses scoped signed URL metadata, redaction, watermark, audit, and retention/legal-hold gates.
- Export and download controls: secure download, CSV, spreadsheet-equivalent export, PDF or approved packet export, filters, generated timestamp, export actor, company, visible columns, filename rules, redaction, watermarking, and route/audit references are verified.
- Route failure matrix: `docs/documents-route-failure-matrix.md`, `scripts/documents-route-failure-matrix-check.ps1`, and `npm run test:documents:failure-matrix` cover empty, loading, degraded, unauthorized, forbidden, validation failure, conflict, unsafe file, scan pending, server failure, unavailable, stale-source, retry, disabled unsafe actions, permission denial, and no blank screen.
- Visual contract: `docs/documents-visual-contract.md`, `scripts/documents-production-gates-check.ps1`, and `npm run test:documents:production-gates` cover desktop, tablet, keyboard focus, hover, disabled, loading, selected, error, preview density, no raw API text, no clipped columns, no overlapping labels, and no demo rows.
- Accessibility: `docs/documents-accessibility-pass.md`, `scripts/documents-production-gates-check.ps1`, and `npm run test:documents:production-gates` cover keyboard-only workflow, focus order, focus traps, labels, disabled states, confirmation dialogs, semantic table labels, screen-reader status messages, contrast, reduced motion, and no inaccessible actions.
- Post-deploy smoke: `docs/documents-post-deploy-smoke.md`, `scripts/documents-production-gates-check.ps1`, and `npm run test:documents:production-gates` define deployed `/documents` smoke evidence for load, filters, selected detail, preview, upload, generate, download, request, package, matching, export, degraded state, no blank screen, environment, image tag, tested user, and unresolved blocker notes.
- Final production acceptance gate: `docs/documents-final-production-acceptance-gate.md`, `scripts/documents-production-gates-check.ps1`, and `npm run test:documents:production-gates` block signoff when route documentation, permission tests, storage evidence, scan states, retention/legal hold behavior, generated documents, package readiness, export verification, visual checks, accessibility, no demo data, no raw API labels, rollback, or owner approval are missing.
- Template governance: `docs/documents-extended-governance.md`, `scripts/documents-extended-governance-check.ps1`, and `npm run test:documents:extended-governance` verify template governance link evidence for template id, template version, template approval state, source snapshot, generation actor, generation timestamp, download route, export route, and audit.
- Stale-source detection: `docs/documents-extended-governance.md`, `scripts/documents-extended-governance-check.ps1`, and `npm run test:documents:extended-governance` verify stale-source detection for changed load, LTL order, carrier, customer, shipper, location, claim, invoice, task, tracking event, and EDI tender sources.
- Correction approval: `docs/documents-extended-governance.md`, `scripts/documents-extended-governance-check.ps1`, and `npm run test:documents:extended-governance` verify correction approval workflow evidence for reason, before/after values, reviewer, timestamp, downstream impact, manager review, and immutable audit.
- Chain of custody: `docs/documents-extended-governance.md`, `scripts/documents-extended-governance-check.ps1`, and `npm run test:documents:extended-governance` verify chain of custody evidence for actor, action, source, destination, timestamp, route, operation, correlation id, redaction, tenant isolation, and permitted export.
- Visibility preview: `docs/documents-extended-governance.md`, `scripts/documents-extended-governance-check.ps1`, and `npm run test:documents:extended-governance` verify customer/carrier visibility preview evidence for hidden fields, redacted pages, omitted notes, restricted documents, watermarking, expiration, recipient scope, and blocked unsafe release.
- Malware quarantine: `docs/documents-extended-governance.md`, `scripts/documents-extended-governance-check.ps1`, and `npm run test:documents:extended-governance` verify malware quarantine states, safe release, rejection, deletion request, scan retry, blocked preview/download/export/share/OCR/package/matching actions, notification, and security audit.
- Duplicate resolution: `docs/documents-extended-governance.md`, `scripts/documents-extended-governance-check.ps1`, and `npm run test:documents:extended-governance` verify duplicate resolution workflows for merge, link, supersede, reject, keep separate, mark duplicate, original preservation, versions, matches, notes, packages, custody, retention, legal hold, and audit.
- Expiration renewal: `docs/documents-extended-governance.md`, `scripts/documents-extended-governance-check.ps1`, and `npm run test:documents:extended-governance` verify expiration renewal workflow evidence for renewal owner, reminder schedule, replacement upload, approval, rejection, grace period, expired state, compliance impact, task linkage, and notification state.
- Packet PDF assembly rules: `docs/documents-packet-url-data-quality.md`, `scripts/documents-type-gates-check.ps1`, and `npm run test:documents:type-gates` verify packet PDF assembly rules for packet order, cover page, table of contents, bookmarks, page numbers, watermarks, redaction, missing-document placeholders, billing packets, claims packets, compliance packets, customer packets, carrier packets, load packets, and LTL packets.
- Signed URL and session expiry policy: `docs/documents-packet-url-data-quality.md`, `scripts/documents-type-gates-check.ps1`, and `npm run test:documents:type-gates` verify signed URL policy for temporary user-scoped, tenant-scoped, object-key scoped, action-scoped, and session-scoped links; expiry, revocation, recipient scope, download limits, permission changes, quarantine, legal hold, retention, session logout, and audit state.
- Data quality dashboard: `docs/documents-packet-url-data-quality.md`, `scripts/documents-type-gates-check.ps1`, and `npm run test:documents:type-gates` verify data quality dashboard evidence for missing source, missing type, low OCR confidence, unmatched documents, duplicate documents, expired documents, failed scans, stale generated documents, missing package requirements, broken external shares, unsafe portal publications, missing template lineage, missing custody evidence, signed URL policy drift, and safe remediation.
- Document-type acceptance gates: `docs/documents-document-type-acceptance-gates.md`, `scripts/documents-type-gates-check.ps1`, and `npm run test:documents:type-gates` verify document-type acceptance gates for BOL, POD, rate confirmation, invoice packet, claim packet, compliance packet, carrier packet, customer packet, LTL packet, route documentation, generation/upload evidence, preview, redaction, export/download, package inclusion, permissions, retention/legal hold, smoke evidence, stale evidence, permission failure, route documentation mismatch, and unresolved blocker reporting.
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
