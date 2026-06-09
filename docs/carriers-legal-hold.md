# Carrier Legal Hold

Carrier Legal Hold records support legal hold state, reason, owner, effective date, and release approval. The contract exists to Block purge and destructive edits while legal hold is active, Surface legal hold in the inspector, and Audit legal hold changes without adding a backend route, migration, build step, IBM deployment, commit, or git push.

## Workflow

| Step | Permission | Evidence | Stable error | Audit operation |
| --- | --- | --- | --- | --- |
| `legal_hold_read_state` | `carriers.read` | Current `legal_hold_state`, `hold_reason`, `hold_owner`, `effective_at`, `release_approval`, `release_reason`, `released_at`, `blocked_actions`, and audit state. | `carrier_legal_hold_query_failed` | `carrier_legal_hold_read` |
| `legal_hold_place` | `carriers.compliance` | `legal_hold_state=active`, reason, owner, effective date, CSRF token, idempotency key, and correlation id. | `carrier_legal_hold_reason_required` | `carrier_legal_hold_placed` |
| `legal_hold_active_blockers` | Route owner | Active hold state and blocked actions before purge, merge, archive, block restore, destructive profile edits, document deletion, compliance deletion, insurance deletion, lane removal, rate removal, or claims and incident deletion. | `carrier_legal_hold_active` | `carrier_legal_hold_blocked_action` |
| `legal_hold_release_approval` | `carriers.admin` | Release approval, release reason, released by, released at, CSRF token, idempotency key, and correlation id. | `carrier_legal_hold_release_approval_required` | `carrier_legal_hold_released` |
| `legal_hold_audit` | `carriers.admin` | Before and after state, actor, route, operation, idempotency key, correlation id, and stable blocked error. | `carrier_legal_hold_audit_failed` | `carrier_legal_hold_update` |

Missing owner evidence must be rejected with `carrier_legal_hold_owner_required`; missing release approval must be rejected with `carrier_legal_hold_release_approval_required`.

## Inspector

The frontend deserializes `CarrierLegalHoldSummary` and renders the Legal Hold inspector section through `carrier_legal_hold_rows`. The section shows hold state, reason, owner, effective date, release approval, release reason, blocked actions, and audit state. Empty carrier payloads render "No legal hold" instead of placeholder legal data.

## Route Coverage

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`. API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Local Gate

Run `scripts/carriers-legal-hold-check.ps1` to verify the Legal Hold contract, docs, and route inventory.
