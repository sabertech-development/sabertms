# EDI Tender Legal And Audit Hold

EDI tender legal and audit hold applies to Saber TMS tender workflow records, raw payloads, parsed payloads, acknowledgments, response payloads, parser logs, dead-letter evidence, audit rows, and local load-creation links tied to claims, disputes, audits, billing issues, litigation, regulatory review, or carrier/customer settlement review.

Prevent deletion, archive cleanup, retention purge, or destructive correction while a hold is active. Hold-protected tenders must remain readable through authorized company-scoped EDI tender routes, and cleanup jobs must skip the affected record family until release evidence is recorded and the normal retention window allows cleanup.

Show hold state only to authorized users. Operators with `loads.tenders.read` can continue normal tender review without seeing restricted legal or audit detail. Users with `loads.tenders.admin`, `loads.admin`, `loads.compliance`, `edi.compliance`, or compatible admin permission can view hold state, reason, route, release route, and audit state.

Routes:

| Method | Route | Purpose | Permission |
| --- | --- | --- | --- |
| GET | `/api/loadboard/loads/tenders/:tender_id/legal-hold` | Read company-scoped tender hold state and audit summary. | `loads.tenders.admin` |
| PUT | `/api/loadboard/loads/tenders/:tender_id/legal-hold` | Create, update, or release legal/audit hold state. | `loads.tenders.admin` |

`PUT /api/loadboard/loads/tenders/:tender_id/legal-hold` requires authentication, company scope, partner scope where applicable, `x-sabertms-csrf: loads.v1`, idempotency key, current tender `expected_updated_at`, hold reason, hold owner, hold source, and release reason when releasing.

Blocked destructive actions include hard delete, payload delete, payload cleanup, archive cleanup, retention cleanup, retention purge, and destructive correction. Stable denied responses should use `customer_tender_legal_hold_active`, `customer_tender_payload_hold_active`, or `customer_tender_destructive_action_blocked`.

Audit events:

- `customer_tender_legal_hold_created`
- `customer_tender_legal_hold_updated`
- `customer_tender_legal_hold_released`
- `customer_tender_legal_hold_blocked_action`
- `customer_tender_payload_delete_denied`

Audit evidence records company, actor, tender id, partner id, route, operation, hold state, hold reason, affected record family, before state, after state, correlation id, and redacted detail. Restricted legal notes, claim strategy, billing dispute detail, and litigation comments must not be exposed in normal operator rows or exports.

STLoads remains the loadboard of record. This hold controls local Saber TMS EDI tender evidence and must not publish, accept, reject, withdraw, close, requeue, book, chat, or otherwise mutate STLoads board records.
