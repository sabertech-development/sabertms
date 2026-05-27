# EDI tender disaster recovery validation

EDI tender disaster recovery validation verifies Saber TMS EDI tender behavior after database restore, Code Engine rollback, or recovery drill. It adds no runtime route.

STLoads remains the loadboard of record. Recovery validation may compare local Saber TMS tender, load-creation, and STLoads handoff evidence, but it must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Recovery Targets

Define the recovery time target and recovery point target before production readiness review.

- recovery time target: restore EDI / Tenders to a validated operator-ready state inside the approved incident window.
- recovery point target: identify the maximum acceptable EDI tender data loss window and record all missing writes inside the restore gap.
- restore validation before production readiness signoff: production signoff is blocked until the validation owner records route evidence, data-class evidence, tenant isolation evidence, and unresolved recovery gaps.

## Validation Inputs

The disaster recovery procedure and evidence packet must include:

- Database backup identifier.
- restore point.
- validation environment.
- last known good Git commit.
- last known good Docker image digest.
- last known good Code Engine revision.
- database owner, backend owner, integration owner, compliance owner, release owner, and business owner.
- tested company, partner, tender ids, related load ids, payload references, and dead-letter ids.

## Database Restore Validation

After restoring the database backup in a validation environment, verify these EDI tender data classes restore correctly from backups:

| Data class | Validation |
| --- | --- |
| tenders | `GET /api/loadboard/loads/tenders` returns restored company-scoped and partner-scoped tender rows without cross-company leakage. |
| raw payloads | `GET /api/loadboard/loads/tenders/:tender_id/raw-payload` returns only permissioned payload evidence and preserves redaction behavior. |
| parsed payloads | `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload` returns restored operational fields without invented payload state. |
| responses | Accept, reject, retry, response state, response failure, and response history evidence remain linked to the correct tender. |
| acknowledgments | 997, 999, and partner-specific acknowledgment evidence remains linked to the correct inbound or outbound response. |
| events | `GET /api/loadboard/loads/tenders/:tender_id/events` returns restored append-only event history. |
| partner mappings | Trading partner scope, partner profile references, and partner health evidence remain intact. |
| rules | Auto-reject, validation, replay, routing, and partner-specific rule evidence remains versioned and audited. |
| dead-letter records | Dead-letter rows, replay state, suppression state, and resolution evidence remain linked to the source tender and partner. |
| load creation links | Accepted tender load links and rollback evidence still point to the correct local Saber TMS load records. |
| notes | Operator notes, compliance notes, hold notes, and correction notes remain attached to the correct tender and redacted when required. |
| audit logs | Search audit, route audit, export audit, payload audit, correction audit, deletion audit, and retry audit rows remain searchable and company-scoped. |

## Route Evidence

Validate these routes after restore:

- `GET /api/auth/session`
- `/edi`
- `GET /api/loadboard/loads/tenders`
- `GET /api/loadboard/loads/tenders/:tender_id`
- `GET /api/loadboard/loads/tenders/:tender_id/events`
- `GET /api/loadboard/loads/tenders/:tender_id/raw-payload`
- `GET /api/loadboard/loads/tenders/:tender_id/parsed-payload`
- `GET /api/loadboard/loads/tenders/export`
- `GET /api/loadboard/loads/tenders/partners/health`
- `POST /api/loadboard/loads/tenders/:tender_id/accept`
- `POST /api/loadboard/loads/tenders/:tender_id/reject`
- `POST /api/loadboard/loads/tenders/:tender_id/retry-response`
- `POST /api/loadboard/stloads/push?load_id={load_id}` for explicit post-create handoff separation only

Mutation route validation must use approved recovery-test company data, CSRF, idempotency keys, expected timestamps, permissioned users, and audit verification. Do not mutate production customer tenders during a validation drill.

## Required Checks

- Verify company scope and partner scope after restore.
- Verify read-only users cannot view raw payload, pricing, margin, export, partner admin, replay, or dead-letter controls.
- Verify restored exports exclude restricted fields and write audit evidence.
- Verify restored accept and reject evidence does not create duplicate local loads or duplicate response records.
- Verify restored response retry uses idempotency and does not duplicate outbound responses.
- Verify archived, suppressed, canceled, and active tenders retain the documented archive-scope behavior.
- Verify legal hold and deletion policy still block destructive cleanup.
- Verify migration rollback notes, dependency map, monitoring alerts, runbook, and post-deploy checklist still match the restored route surface.

## Recovery Gaps

Record recovery gaps with:

- affected data class
- affected company
- affected partner
- affected tender id
- route evidence
- expected restored state
- actual restored state
- data loss window
- owner
- severity
- mitigation
- disposition
- signoff decision

Production signoff is blocked until restore validation before production readiness signoff is complete and every recovery gap has an owner and disposition.
