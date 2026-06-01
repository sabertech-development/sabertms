# Documents Disaster Recovery Restore Drill

This runbook verifies that Documents can be restored after a database or object-storage recovery without losing operational evidence, crossing company boundaries, or weakening document permissions. It adds no backend route.

## Scope

The drill restores document metadata and object files together. Validation covers `documents`, document versions, links, notes, annotations, retention policies, legal holds, lifecycle transitions, storage lifecycle transitions, legacy import evidence, webhook/subscription evidence, and `search_audit_log` custody rows.

The drill must use production-like company-scoped records from a restored environment. Demo records, placeholder rows, fabricated browser state, and cross-company fixtures are not acceptable evidence.

## Targets

- RTO: restore the Documents workflow to validated operator-ready state inside the incident window approved by operations.
- RPO: record the maximum accepted document data loss window and list every missing upload, version, link, lifecycle transition, webhook event, or audit row inside that gap.
- Company scope: restored rows must stay bound to the original `company_name`; no route may reveal another company document, object key, audit row, link, or policy.

## Restore Steps

1. Record backup id, restore point, restore start time, restore finish time, source database, target database, tested commit, tested image, and operator.
2. Restore database rows and object files for the same restore point.
3. Verify document metadata and object files together for each sampled document.
4. Verify hash verification using stored `file_hash`, storage metadata hash, or documented legacy source hash when a legacy import preserved an external object reference.
5. Verify link verification for load, task, invoice, claim, tracking event, request, package, portal publication, and legacy import evidence where present.
6. Verify permission verification through authenticated users with view, download, admin, restore, export, and restricted/no-access roles.
7. Verify audit history verification through route-owned audit evidence and custody metadata.
8. Record every failed check, owner, disposition, and whether production readiness remains blocked.

## Route Checks

- `GET /api/documents/:id`
- `GET /api/documents/:id/audit`
- `GET /api/documents/:id/links`
- `GET /api/documents/:id/versions`
- `GET /api/documents/:id/retention`
- `GET /api/documents/:id/legal-hold`
- `POST /api/documents/:id/download`
- `GET /api/documents/:id/portal-publications`
- `GET /api/documents/imports/legacy/:batch_id`
- `GET /api/documents/webhooks/deliveries/:delivery_id`

## Acceptance Criteria

- Metadata and object files together validate for every sampled document.
- Hash verification passes or has an approved exception tied to immutable legacy source evidence.
- Link verification proves linked records still exist inside the same company.
- Permission verification proves restricted documents, legal holds, retention blocks, downloads, exports, and admin-only policy routes remain enforced.
- Audit history verification proves upload, import, review, link, version, retention, legal hold, storage lifecycle, restore, download, share, webhook, and purge evidence retains actor, company, route, operation, correlation id, record id, custody, and timestamp.
- Restore evidence names RTO, RPO, backup id, restore point, tested migration set, tested route set, command output, owner, accepted gaps, and release decision.

Production readiness is blocked when metadata or object files are missing, hash verification fails without approval, company scope cannot be proven, permissions regress, audit rows lose custody evidence, or any required route check fails.
