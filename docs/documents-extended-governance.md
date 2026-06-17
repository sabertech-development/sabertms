# Documents extended governance

Documents extended governance covers template lineage, stale-source detection, correction approval, chain of custody, customer/carrier visibility preview, malware quarantine, duplicate resolution, and expiration renewal. It uses the existing company-scoped Documents routes listed below and adds no runtime route by itself.

Route coverage:
- `POST /api/documents/generate`
- `GET /api/documents/:id`
- `GET /api/documents/:id/audit`
- `GET /api/documents/:id/timeline`
- `GET /api/documents/:id/graph`
- `GET /api/documents/:id/compare`
- `GET /api/documents/:id/visibility`
- `PUT /api/documents/:id/visibility`
- `GET /api/documents/:id/preview`
- `POST /api/documents/:id/download`
- `POST /api/documents/:id/share`
- `GET /api/documents/:id/portal-publications`
- `POST /api/documents/:id/portal-publications`
- `POST /api/documents/:id/portal-publications/:publication_id/unpublish`
- `GET /api/documents/:id/corrections`
- `POST /api/documents/:id/corrections`
- `POST /api/documents/:id/review`
- `GET /api/documents/:id/matching-confidence`
- `PUT /api/documents/:id/matching-confidence`
- `GET /api/documents/:id/matching-conflicts`
- `POST /api/documents/:id/matching-conflicts/resolve`
- `POST /api/documents/:id/classify`
- `GET /api/documents/:id/versions`
- `POST /api/documents/:id/versions`
- `GET /api/documents/:id/versions/:version_id`
- `POST /api/documents/duplicates/validate`
- `POST /api/documents/:id/duplicates/mark`
- `POST /api/documents/merge`
- `POST /api/documents/:id/links`
- `DELETE /api/documents/:id/links/:link_id`
- `GET /api/documents/:id/expiration`
- `POST /api/documents/:id/expiration`
- `GET /api/documents/:id/retention`
- `POST /api/documents/:id/retention`
- `GET /api/documents/:id/legal-hold`
- `PUT /api/documents/:id/legal-hold`
- `POST /api/documents/:id/storage-lifecycle`
- `GET /api/documents?status=scan_failed`
- `GET /api/documents?status=scan_pending`
- `GET /api/documents?status=expired`
- `GET /api/documents?status=legal_hold`
- `POST /api/documents/bulk`
- `POST /api/documents/requests`
- `POST /api/documents/requests/:request_id/reminders`
- `POST /api/documents/requests/:request_id/documents`

## Template Governance

Every generated document must persist template id, template version, template approval state, source data snapshot, generation actor, generation timestamp, source record, download route, export route, and audit evidence. Generated-document lineage is visible where permitted in detail, packages, export, audit, disputes, custody timelines, and generated-document review. Unapproved template usage is release-blocking unless the document type is explicitly configured for manual generation and the source snapshot is complete.

Required evidence:
- `template_id`
- `template_version`
- `template_approval_state`
- `source_data_snapshot`
- `source_snapshot_redacted`
- `generated_by`
- `generated_at`
- `document_generated`
- `download_route`
- `export_route`

## Stale-Source Detection

Stale-source detection compares the generated or approved document source snapshot against the current linked load, LTL order, carrier, customer, shipper, location, claim, invoice, or source record. Changed source data must mark affected documents as one of `needs_review`, `needs_regeneration`, `stale`, or `superseded` based on document type and business rule. Stale documents must surface regeneration prompts, supervisor review, safe notifications, and audit evidence without exposing restricted source fields.

Required source types:
- `load`
- `ltl_order`
- `carrier`
- `customer`
- `shipper`
- `location`
- `claim`
- `invoice`
- `task`
- `tracking_event`
- `edi_tender`

## Correction Approval

Manager-approved corrections are required when corrections affect metadata, matching, classification, generated output, visibility, packet inclusion, source linkage, or customer/carrier-facing state. Correction approval evidence must capture reason, before values, after values, evidence pointers, reviewer, reviewer role, timestamp, downstream impact, permission decision, immutable audit history, and whether a replacement version was created.

Correction states:
- `requested`
- `approved`
- `rejected`
- `applied`
- `manager_review_required`
- `downstream_update_pending`

## Chain Of Custody

Custody evidence must record who uploaded, generated, viewed, previewed, downloaded, shared, approved, rejected, classified, matched, corrected, archived, restored, purged, exported, packaged, published, expired, renewed, quarantined, released, or superseded each document and when. Custody records are searchable through audit/timeline routes and exportable only where permitted. Custody evidence must stay company-scoped, redacted, immutable, and correlation-safe.

Required custody fields:
- `actor`
- `action`
- `source`
- `destination`
- `timestamp`
- `route`
- `operation`
- `correlation_id`

## Visibility Preview

Customer and carrier visibility preview must show exactly what the recipient will see before publish, share, notification, package export, or portal publication. The preview must highlight hidden fields, redacted pages, omitted notes, restricted documents, watermarking, expiration, recipient scope, download limits, share approval, and portal state. Restricted documents, unsafe documents, internal notes, provider payloads, private contacts, margin/cost data, and cross-company records must be blocked before external release.

Recipient scopes:
- `customer`
- `carrier`
- `driver`
- `accounting`
- `compliance`
- `claims`
- `internal`

## Malware Quarantine

Malware quarantine uses scan states and lifecycle controls to block preview, download, export, share, OCR, package inclusion, matching, portal publication, billing handoff, compliance handoff, and claims packet submission while a document is quarantined or unsafe. Supported operator outcomes are quarantine, safe release, rejection, deletion request, scan retry, uploader notification, and security audit. Security review may inspect metadata and audit evidence only; file bytes remain blocked unless an explicit security-review policy permits access.

Quarantine states:
- `scan_pending`
- `scan_failed`
- `infected`
- `unknown`
- `quarantined`
- `security_review`
- `safe_release`
- `rejected`
- `deletion_requested`
- `scan_retry`

## Duplicate Resolution

Duplicate resolution supports merge, link, supersede, reject, keep separate, and mark duplicate with required reason, evidence, actor, and audit history. Original files, versions, matches, notes, annotations, packages, links, source references, custody events, retention state, legal hold state, and package references must remain preserved. Duplicate candidates come from hash, load/document type/file name, load/document type/file size, source id, and relationship graph evidence.

Resolution actions:
- `merge`
- `link`
- `supersede`
- `reject`
- `keep_separate`
- `mark_duplicate`

## Expiration Renewal

Expiration renewal supports renewal owner, reminder schedule, replacement upload, approval, rejection, grace period, expired state, and compliance impact for insurance, authority, W-9, licenses, contracts, compliance documents, carrier packets, customer-required documents, and custom expiring documents. Renewal state links to carriers, customers, locations, assets, compliance holds, tasks, notifications, document requests, reminder routes, and replacement versions.

Renewal evidence:
- `renewal_owner`
- `reminder_schedule`
- `replacement_upload`
- `approval`
- `rejection`
- `grace_period`
- `expired_state`
- `compliance_impact`
- `task_id`
- `notification_state`

Release is blocked when any extended-governance workflow lacks route documentation, permission evidence, audit/custody evidence, redaction proof, tenant isolation, safe failure behavior, or owner signoff.

This adds no backend route, API route, browser route, migration, IBM deployment route, STLoads mutation route, build step, commit, git push, or deploy.
