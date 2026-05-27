# EDI tender deletion policy

EDI tender deletion policy defines whether tenders, payloads, responses, events, notes, and dead-letter records can ever be hard-deleted. It adds no normal operator delete route.

STLoads remains the loadboard of record. This policy governs local Saber TMS EDI tender evidence only and must not create, publish, withdraw, close, requeue, book, chat, or mutate STLoads board records.

## Default Rule

No normal operator workflow may hard-delete EDI tender records. Normal operational removal must prefer correction, cancel, suppress, archive, or retention workflows over hard deletion.

Use these non-destructive paths first:

- correction for field, validation, mapping, or partner-profile fixes
- cancel for customer-withdrawn or invalid tender workflow state
- suppress for duplicate, malformed, spam, or non-actionable inbound records
- archive for terminal tenders that should leave active operations
- retention workflows for reviewed payload cleanup after retention, legal hold, and audit checks pass

## Data Classes

| Data | Default policy |
| --- | --- |
| tenders | Do not hard-delete through normal operator routes. Terminal tenders move to archive or corrected state. |
| payloads | Do not hard-delete while legal hold, audit hold, customer dispute, billing issue, claim, or partner dispute exists. Payload retention cleanup must be reviewed and audited. |
| responses | Preserve accept, reject, retry, acknowledgment, and failure evidence. Use correction or replay evidence instead of deletion. |
| events | Events are append-only audit evidence. Do not delete outside approved compliance cleanup. |
| notes | Preserve operational notes unless a compliance redaction or restricted-data cleanup plan approves removal. |
| dead-letter records | Suppress, resolve, replay, or archive dead-letter records before considering hard deletion. |

## Authorized Hard Delete

Hard deletion is restricted to authorized administrative or compliance workflows if supported. Approval must prove:

- the record is outside retention requirements
- no legal hold applies
- no audit hold applies
- no open customer dispute, carrier dispute, billing issue, claim, settlement, or partner response investigation remains
- the affected company, partner, tender ids, payload references, response ids, event ids, note ids, and dead-letter ids are listed
- rollback or restore evidence exists
- compliance owner, database owner, release owner, and business owner approval are recorded

If any condition is missing, the request must fail with an operator-safe denial such as `customer_tender_payload_hold_active`, `customer_tender_payload_delete_forbidden`, or a route-specific compliance denial.

## Route Policy

| Route | Deletion policy |
| --- | --- |
| `GET /api/loadboard/loads/tenders` | Uses archive scope for active, archived, or all records. It does not delete records. |
| `GET /api/loadboard/loads/tenders/export` | Exports permitted records with redaction and audit evidence. It does not delete records. |
| `POST /api/loadboard/loads/tenders/:tender_id/hold` | Applies operational, legal, audit, or review holds. Holds block destructive cleanup. |
| `POST /api/loadboard/loads/tenders/:tender_id/validation-resolution` | Supports correction without deleting the original evidence. |
| `POST /api/loadboard/loads/tenders/:tender_id/payload-retention/cleanup` | Evaluates cleanup eligibility and must skip held or ineligible data. |
| `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/raw` | Compliance/admin-only destructive payload cleanup, where supported, after retention and hold checks. |
| `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/parsed` | Compliance/admin-only destructive payload cleanup, where supported, after retention and hold checks. |
| `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/acknowledgments` | Compliance/admin-only destructive acknowledgment cleanup, where supported, after retention and hold checks. |
| `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/responses` | Compliance/admin-only destructive response cleanup, where supported, after retention and hold checks. |
| `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/parser-logs` | Compliance/admin-only destructive parser-log cleanup, where supported, after retention and hold checks. |
| `DELETE /api/loadboard/loads/tenders/:tender_id/payload-retention/hard-delete` | Exceptional compliance/admin cleanup only; it must never be a normal operator workflow. |

## Audit Requirements

Audit every delete, correction, suppression, and archive action.

Audit evidence must include company, partner, tender id, affected record ids, route, operation, actor, permission, reason, before state, after state, legal hold result, retention result, approval reference, correlation id, and redacted payload references.

Required audit event names include:

- `customer_tender_correction_requested`
- `customer_tender_correction_applied`
- `customer_tender_cancelled`
- `customer_tender_suppressed`
- `customer_tender_archived`
- `customer_tender_payload_cleanup_evaluated`
- `customer_tender_payload_cleanup_executed`
- `customer_tender_payload_delete_denied`
- `customer_tender_delete_rejected`

## Production Blockers

The EDI / Tenders tab is not production ready when:

- normal operator routes can hard-delete tenders, payloads, responses, events, notes, or dead-letter records
- archive scope is missing from tender list or export review paths
- correction workflows delete original evidence instead of appending corrected evidence
- suppress or archive actions lack audit evidence
- legal hold or audit hold checks are missing
- hard delete can run without authorized administrative or compliance workflows
- delete, correction, suppression, or archive audit evidence is missing

Deletion policy is complete only when normal operational removal uses correction, cancel, suppress, archive, or retention workflows, hard deletion is exceptional and approval-gated, and every destructive or corrective action is auditable.
