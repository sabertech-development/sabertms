# Documents final production acceptance gate

Documents final production acceptance gate is the blocker checklist for accepting the Documents tab as production ready. It requires current, consistent evidence for route documentation, permissions, storage, scan states, generated documents, package readiness, export verification, visual checks, accessibility, smoke, rollback, and owner approval.

Required gate evidence:
- Route documentation in `apiroutes.md` for every Documents browser route, API route, route-owned permission, stable error, audit operation, and migration impact.
- Backend permission tests for view, upload, preview, download, approve, reject, archive, delete, restore, purge, OCR, link, export, share, portal publication, import, webhook, subscription, retention, legal hold, and admin policy routes.
- Frontend route tests for library filters, selected detail, preview, download, upload, request, package, matching, export, lifecycle, retention, legal hold, and no demo data.
- Storage evidence for immutable original object keys, derived version keys, tenant-scoped object keys, bucket, encryption, signed URL policy, checksum, and append-only original preservation.
- Scan-state evidence for pending, clean, failed, infected, unknown, unsafe file, and unsupported preview behavior across preview, download, share, portal publication, package, handoff, export, and review controls.
- Retention, legal hold, archive, restore, purge approval, purge denial, evidence preservation, and audit behavior.
- Generated documents evidence for approved document types, template id, template version, source data snapshot, generation actor, generation timestamp, download route, export route, and audit evidence.
- Package readiness evidence for billing packet, claims packet, carrier packet, customer packet, compliance packet, load packet, LTL packet, ordered items, redaction, watermark, scan-clean rules, and package download intent.
- Export verification for secure download, CSV, Excel or approved spreadsheet-equivalent export, PDF or approved packet export, generated timestamp, export actor, company, visible columns, redaction, watermark, filename rules, and route/audit references.
- Photo evidence for metadata, source record, timestamp, optional location handling, location redaction, classification, claim linkage, accessorial linkage, permission gating, and audit events.
- Split, merge, rotate, reorder, remove, and extract page operations with immutable original preservation, reason, source references, and audit history.
- External share and portal publication with expiration, revocation, recipient scope, watermarking, download limits, restricted document blocks, private contact blocks, provider payload blocks, cross-company blocks, and audit evidence.
- Email ingestion for trusted sender, untrusted sender, attachment extraction, spam/unsafe handling, source matching, duplicate detection, safe review state, and ingestion audit.
- Webhook and subscription event evidence for document created, uploaded, generated, classified, matched, approved, rejected, expired, published, requested, received, versioned, and archived events with idempotency, tenant scope, redaction, correlation, retry, and failure handling.
- Visual contract evidence from `docs/documents-visual-contract.md`.
- Accessibility evidence from `docs/documents-accessibility-pass.md`.
- Route failure matrix evidence from `docs/documents-route-failure-matrix.md`.
- Post-deploy smoke evidence from `docs/documents-post-deploy-smoke.md`.
- Rollback or forward-fix evidence, migration order, known residual risk owner, support runbook pointer, and owner approval.

Release blockers:
- Any missing or stale route documentation.
- Any missing permission, tenant isolation, CSRF, idempotency, audit, storage, scan, export, share, portal publication, retention, legal hold, purge, import, webhook, subscription, visual, accessibility, smoke, or rollback evidence.
- Any evidence inconsistent with implemented routes.
- Any fabricated document bytes, placeholder records, demo rows, raw API labels, unrestricted signed URL, cross-company record, private contact, provider payload, margin/cost value, internal note, or unredacted restricted field in production-facing flows.
- Any missing explicit evidence for no raw API labels in the library, inspector, preview, upload, export, download, share, package, request, matching, retention, legal hold, and purge workflows.
- Any blank-screen state or inaccessible required action.
- Any missing owner approval.

Focused gate checks:
- `scripts/documents-route-failure-matrix-check.ps1` validates route failure coverage and `apiroutes.md` alignment.
- `scripts/documents-production-gates-check.ps1` validates visual, accessibility, post-deploy smoke, final acceptance, readiness review, route docs, frontend CSS contract, and package script alignment.
- `npm run test:documents:failure-matrix`
- `npm run test:documents:production-gates`

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
