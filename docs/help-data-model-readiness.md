# Help Data Model And Migration Readiness

HELP-019 documents migration readiness only. No migration is added in this pass.

## Storage Contracts

Required Help storage contracts:

- `articles`: knowledge base article content, category, module, role, status, updated time, and tenant-safe metadata.
- `article_visibility`: role, permission, tenant, and support/admin-only visibility rules.
- `requests`: request header, tenant, requester, status, severity, affected module, related record, ownership, and timestamps.
- `request_comments`: customer-visible comments, internal-only comment flags, author, and redaction state.
- `request_attachments`: file metadata, scan state, availability, removal state, and redacted storage references.
- `request_timeline_events`: customer-safe lifecycle events, status changes, comments, attachments, escalation, close, and reopen.
- `known_issues`: customer-safe issue/problem notices, affected modules, workaround, status, and next update.
- `status_notices`: module health, provider health, degraded service notices, and maintenance windows.
- `consent_grants`: request-scoped workspace inspection consent grant, denial, expiration, revocation, and audit metadata.
- `notification_attempts`: notification event, attempt state, failure reason safely stored, retry state, and audit reference.
- `audit_events`: actor, tenant, request, route, action, timestamp, and redacted metadata.

## Index Readiness

Every tenant-owned table needs company/tenant-first indexes. Required query indexes cover tenant, status, severity, updated time, requester, module, and search. Request list and search surfaces need compound indexes for tenant plus status, tenant plus severity, tenant plus updated time, tenant plus requester, tenant plus module, and tenant plus normalized search text.

## Permissions

All persistent Help reads and writes require row-level tenant scope. Restricted-field redaction is required for internal comments, raw diagnostics, provider payloads, credential state, storage paths, signed URLs, private notes, support/admin-only metrics, and internal owner queues.

## Retention And Purge

Retention and purge behavior must be tenant-scoped, legal-hold aware, attachment-delete aware, and audit-retention aware. Audit events should remain append-only except under approved retention rules. Purge jobs must preserve enough redacted audit evidence to prove customer-safe deletion actions.

## Rollback Considerations

Rollback considerations must include exporting tenant-scoped request headers, comments, attachment metadata, timeline events, notification attempts, consent grants, and audit events before dropping any Help-owned storage. Rollback must avoid exposing restricted fields in export logs.

## Seed-Data Policy

Do not add fake/demo customer records. Seed data may include system-owned article templates and empty status categories only when tenant-safe, non-customer-specific, and clearly marked as product seed data.
