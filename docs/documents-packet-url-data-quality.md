# Documents packet, signed URL, and data quality contract

Documents packet, signed URL, and data quality contract defines packet PDF assembly rules, temporary link policy, and the route-backed data quality dashboard for the production Documents tab. It uses existing Documents routes and adds no runtime route by itself.

Route coverage:
- `GET /api/documents`
- `POST /api/documents/export`
- `POST /api/documents/bulk`
- `POST /api/documents/packages`
- `POST /api/documents/packages/:package_id/download`
- `POST /api/documents/billing/packet-readiness`
- `POST /api/documents/claims/packet-readiness`
- `POST /api/documents/compliance/handoff`
- `GET /api/documents/:id`
- `GET /api/documents/:id/preview`
- `POST /api/documents/:id/download`
- `GET /api/documents/:id/quality`
- `PUT /api/documents/:id/quality`
- `GET /api/documents/:id/matching-confidence`
- `PUT /api/documents/:id/matching-confidence`
- `GET /api/documents/:id/recognized-codes`
- `POST /api/documents/:id/recognized-codes`
- `GET /api/documents/:id/visibility`
- `PUT /api/documents/:id/visibility`
- `GET /api/documents/:id/portal-publications`
- `POST /api/documents/:id/portal-publications`
- `POST /api/documents/:id/share`
- `GET /api/documents/:id/expiration`
- `POST /api/documents/:id/expiration`
- `GET /api/documents/:id/retention`
- `POST /api/documents/:id/retention`
- `GET /api/documents/:id/legal-hold`
- `PUT /api/documents/:id/legal-hold`
- `GET /api/documents/:id/timeline`
- `GET /api/documents/:id/audit`
- `POST /api/documents/observability/events`

## Packet PDF Assembly Rules

Packet assembly rules define the order, cover page, table of contents, bookmarks, page numbers, watermarks, redaction, included document types, missing-document placeholders, and route/audit evidence for packet workflows. Packet rules apply to billing packets, claims packets, compliance packets, customer packets, carrier packets, load packets, and LTL packets.

Packet rules:
- Billing packet order: cover page, table of contents, rate confirmation, BOL, POD, invoice, accessorial proof, lumper receipt, scale ticket, supporting notes.
- Claims packet order: cover page, table of contents, claim form, POD, BOL, OS&D/photo evidence, inspection note, carrier notice, customer evidence, invoice, correspondence.
- Compliance packet order: cover page, table of contents, authority, insurance, W-9, compliance documents, expiration summary, validation results.
- Customer packet order: cover page, table of contents, customer-visible BOL, POD, customer-required documents, redacted exceptions, approved photos.
- Carrier packet order: cover page, table of contents, carrier packet, authority, insurance, W-9, onboarding/compliance documents.
- Load packet order: cover page, table of contents, load documents, generated documents, requests, approvals, audit references.
- LTL packet order: cover page, table of contents, quote/tender evidence, pickup evidence, tracking evidence, POD, accessorial proof, invoice support.

Packet gates:
- Missing required documents render missing-document placeholders rather than silently omitting evidence.
- Redaction must apply before external packet release.
- Watermarking must reflect recipient, document status, and visibility policy.
- Page numbers and bookmarks must not expose hidden document names.
- Package download remains an intent route unless approved storage evidence exists for assembled file bytes.

## Signed URL And Session Expiry Policy

Signed URLs are temporary, action-scoped, user-scoped, tenant-scoped, object-key scoped, and session-scoped. Default expiry is `session_scoped_15m`. Links must be invalidated by expiration, revocation, recipient-scope change, permission change, legal hold change, retention change, quarantine, scan-state change, ownership change, document deletion, package revision, external share revocation, portal unpublish, maximum-download limit, or session logout.

Required signed URL fields:
- `url`
- `expires_at`
- `action`
- `tenant`
- `user`
- `object`
- `document_id`
- `recipient_scope`
- `download_limit`
- `revocation_state`
- `audit_state`

Expired-link behavior:
- Preview returns unavailable preview state.
- Download returns denied access with stable expired-link language.
- Share and portal links show expired or revoked state with no file bytes.
- Package download requires a fresh package download intent.
- Audit records attempted expired, revoked, denied, and successful access.

## Data Quality Dashboard

The Documents data quality dashboard is route-backed by `GET /api/documents`, `GET /api/documents/:id/quality`, matching, duplicate, expiration, retention, legal hold, visibility, package readiness, and observability routes. It surfaces missing source, missing type, low OCR confidence, unmatched documents, duplicate documents, expired documents, failed scans, stale generated documents, missing package requirements, broken external shares, unsafe portal publications, missing template lineage, missing custody evidence, and signed URL policy drift.

Data quality issues:
- `missing_source`
- `missing_type`
- `low_ocr_confidence`
- `unmatched_document`
- `duplicate_document`
- `expired_document`
- `failed_scan`
- `stale_generated_document`
- `missing_package_requirement`
- `broken_external_share`
- `unsafe_portal_publication`
- `missing_template_lineage`
- `missing_custody_evidence`
- `signed_url_policy_drift`

Safe remediation actions:
- assign owner
- request correction
- request replacement
- retry scan
- mark duplicate
- keep separate
- create package requirement
- update visibility
- revoke share
- unpublish portal record
- update expiration
- apply retention or legal hold
- record quality check
- suppress false positive with reason

Data quality release evidence must cover issue counts, issue route, affected document ids, remediation eligibility, permission denial, tenant isolation, false-positive suppression, audit events, and no demo rows. Bulk review may use `POST /api/documents/bulk` only where the action is already permissioned and safe for the selected document states.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
