# Carrier Owner Labels

## Scope

Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, compliance, accounting, claims, or carrier sales owner. Carrier owner labels are represented in the frontend by `CarrierOwnerLabelPolicy` and `CarrierOwnerLabel`, checked by `carrier_owner_label_policies`, surfaced by `carrier_owner_label_rows`, and verified by `scripts/carriers-owner-labels-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_owner_label_supported_groups` | Label each task and route by frontend, backend, middleware, database, docs, QA, DevOps, operations, compliance, accounting, claims, or carrier sales owner. | `carrier_owner_label_missing` | `carrier_owner_label_supported_groups_reviewed` |
| `carrier_owner_label_task_accountability` | Each carrier task has one accountable owner and optional supporting owners. | `carrier_owner_label_missing` | `carrier_owner_label_task_assigned` |
| `carrier_owner_label_route_accountability` | Keep one accountable owner per production route. | `carrier_owner_label_multiple_accountable_owners` | `carrier_owner_label_route_assigned` |
| `carrier_owner_label_signoff` | Use owner labels for signoff. | `carrier_owner_label_signoff_missing` | `carrier_owner_label_signoff_recorded` |
| `carrier_owner_label_change_history` | Document owner changes with before and after owner, reason, actor, date, and route impact. | `carrier_owner_label_change_history_missing` | `carrier_owner_label_change_documented` |
| `carrier_owner_label_route_impact` | Document route impact for each owner label. | `carrier_owner_label_route_impact_missing` | `carrier_owner_label_route_impact_documented` |

## Owner Groups

Supported accountable owners are `frontend owner`, `backend owner`, `middleware owner`, `database owner`, `docs owner`, `QA owner`, `DevOps owner`, `operations owner`, `compliance owner`, `accounting owner`, `claims owner`, and `carrier sales owner`.

Each task and route must have exactly one accountable owner. Supporting owner groups can review, but they cannot replace the accountable owner for production signoff.

## Route Accountability

Frontend owner covers `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`. Backend owner covers core carrier reads, writes, imports, and stable errors. Middleware owner covers auth, company scope, permissions, CSRF, and idempotency. Database owner covers migrations, indexes, backfills, tenant isolation, and rollback. Docs owner covers `carriers.md`, `apiroutes.md`, feature docs, and route inventory. QA owner covers manual QA, negative tests, smoke checks, and contract checks. DevOps owner covers monitoring, rollback validation, and deployment readiness. Operations owner covers onboarding, assignment eligibility, and task workflows. Compliance owner covers compliance, insurance, authority, legal hold, and identity. Accounting owner covers rates, payment profile, factoring, remittance, and export redaction. Claims owner covers claims, incidents, claim documents, and claim tasks. Carrier sales owner covers carrier profile, contacts, lanes, relationships, and preferred customers.

## Signoff

Use owner labels for signoff. Production signoff is blocked when an owner label is missing, has multiple accountable owners, has no route impact, lacks owner-change history after reassignment, or names an unsupported owner group.

## Change History

Document owner changes whenever a task, route, or production signoff responsibility moves between owner groups. Change history must include before owner, after owner, reason, actor, date, affected tasks, affected routes, and whether signoff evidence must be refreshed.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-owner-labels-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
