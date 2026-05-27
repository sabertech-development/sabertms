# EDI tender migration rollback plan

This document defines the rollback and forward-fix path for EDI tender migrations. It covers tender tables, events, indexes, payload storage, response records, partner mappings, rules, dead-letter records, and load creation links.

STLoads remains the loadboard of record. These steps only govern local Saber TMS EDI tender schema and workflow evidence. They must not create, publish, withdraw, close, requeue, book, or mutate STLoads board records.

## Migration Scope

| Migration | Scope | Rollback posture |
| --- | --- | --- |
| `0029_customer_tenders.sql` | Base customer tender table, company scope, tender status, lane, rate, notes, references, and load creation links. | High caution. Stop tender writes, preserve active rows, export affected records when required, then use the existing rollback SQL only after data disposition is approved. |
| `0054_customer_tender_partner_isolation.sql` | Trading partner isolation and partner-required constraints. | High caution. Removing partner constraints can weaken access controls; prefer forward fix unless rollback is approved by engineering, database owner, and security owner. |
| `0055_customer_tender_query_indexes.sql` | Query metadata columns and indexes for list, export, saved views, exception queues, and hot queues. | Medium caution. Index drops are reversible, but column removal can lose operational review state. Prefer disabling route usage or forward fixing bad indexes before dropping columns. |

## Data Safety Requirements

Keep rollback compatible with production data safety:

- Stop EDI tender intake, accept, reject, hold, retry, replay, rule, and export-changing deployments before any destructive rollback.
- Preserve tender rows, raw payload references, parsed payload fields, outbound response records, acknowledgments, events, notes, partner mappings, rule history, dead-letter records, and load creation links.
- Preserve audit rows that prove who viewed, exported, accepted, rejected, retried, replayed, or changed tender workflow state.
- Do not delete operator-entered notes, dispatch decisions, customer references, pricing review evidence, capacity review evidence, or duplicate-resolution evidence without written release-owner approval.
- Confirm legal hold and retention policy before removing payload storage or event records.

## Rollback Paths

1. Frontend rollback: deploy the last known good frontend revision when the issue is display-only and the backend schema is compatible.
2. API rollback: deploy the last known good backend image when routes are compatible with the current database schema.
3. Forward fix: add a corrective migration or route guard when rollback would remove production tender data, weaken tenant isolation, or orphan load creation links.
4. Database rollback: run approved rollback SQL only after backup verification, affected-row review, and business approval.
5. Traffic hold: temporarily disable affected EDI tender actions when schema correction cannot safely finish during the incident window.

## Irreversible Migration Steps

Treat the following as irreversible migration steps unless a verified backup restore path exists:

- Dropping tender tables that contain active or historical tenders.
- Dropping columns that hold raw payload references, parsed payload data, control numbers, response state, acknowledgments, partner mappings, rule decisions, dead-letter reasons, or load creation links.
- Rewriting company scope, trading partner scope, customer identity, tender id, control number, or related load id values.
- Deleting indexes only when the application depends on the index for safe tenant-scoped query performance under production volume.
- Purging event, note, export, or audit evidence before retention and legal hold checks.

## Verification

Run migration verification before deployment and again after rollback or forward fix:

- Confirm `GET /api/loadboard/loads/tenders` returns only company-scoped and partner-scoped records.
- Confirm `GET /api/loadboard/loads/tenders/export` applies the same filters and redaction as the list route.
- Confirm `POST /api/loadboard/loads/tenders/:tender_id/accept` still creates at most one local load and preserves the load creation link.
- Confirm `POST /api/loadboard/loads/tenders/:tender_id/reject` still records the tender decision and audit event.
- Confirm `POST /api/loadboard/loads/tenders/:tender_id/retry-response` still requires CSRF, idempotency, permission, company scope, partner scope, and concurrency protection.
- Confirm `GET /api/loadboard/loads/tenders/:tender_id/events` still returns preserved tender event history.
- Confirm indexes support list, saved view, exception, and export routes without full-tenant scans.
- Confirm no rollback step exposes cross-company, cross-partner, raw payload, pricing, margin, export, rule, replay, or partner admin data.

## Release Evidence

Record migration id, database name, backup reference, release owner, database owner, affected routes, row counts, rollback decision, forward-fix decision, verification commands, smoke results, and signoff before production deployment.
