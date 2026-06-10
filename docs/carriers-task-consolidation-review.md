# Carrier Task Consolidation Review

## Scope

This review completes the final Carrier checklist item:

- Review all Carrier tasks for duplicate or overlapping scope.
- Merge repeated requirements without losing acceptance criteria.
- Preserve route, permission, audit, testing, fraud/payment, compliance, and production-readiness requirements.
- Renumber the task list after consolidation.

No backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push is added by this consolidation review.

## Production Controls

| Control | Stable error | Audit operation |
| --- | --- | --- |
| `carrier_task_consolidation_duplicate_scope_review` | `carrier_task_consolidation_duplicate_scope_unreviewed` | `carrier_task_consolidation_duplicate_scope_reviewed` |
| `carrier_task_consolidation_merge_acceptance_criteria` | `carrier_task_consolidation_acceptance_criteria_lost` | `carrier_task_consolidation_acceptance_criteria_preserved` |
| `carrier_task_consolidation_preserve_route_requirements` | `carrier_task_consolidation_route_requirements_lost` | `carrier_task_consolidation_routes_preserved` |
| `carrier_task_consolidation_preserve_permission_audit_testing` | `carrier_task_consolidation_permission_audit_testing_lost` | `carrier_task_consolidation_permission_audit_testing_preserved` |
| `carrier_task_consolidation_preserve_fraud_payment_compliance_readiness` | `carrier_task_consolidation_readiness_requirement_lost` | `carrier_task_consolidation_readiness_preserved` |
| `carrier_task_consolidation_renumbered_list` | `carrier_task_consolidation_renumbering_missing` | `carrier_task_consolidation_renumbering_reviewed` |
| `carrier_task_consolidation_route_impact` | `carrier_task_consolidation_route_impact_missing` | `carrier_task_consolidation_route_impact_documented` |

The frontend mirror uses `CarrierTaskConsolidationPolicy`, `CarrierTaskConsolidationReview`, `carrier_task_consolidation_policies`, `carrier_task_consolidation_reviews`, `carrier_task_consolidation_review_is_complete`, and `carrier_task_consolidation_rows`.

## Review Matrix

| Review area | Merge decision | Preserved requirements |
| --- | --- | --- |
| duplicate and overlapping scope review | Completed task contracts remain as the source of truth; repeated checklist text is not duplicated. | route, permission, audit, testing, production-readiness |
| merged repeated requirements | Acceptance criteria stay in the completed docs, source tests, route docs, and checker scripts. | route, permission, audit, testing, fraud/payment, compliance |
| route requirements preserved | All carrier browser and API routes remain listed in this document and `apiroutes.md`. | route, audit, testing, production-readiness |
| permission, audit, and testing requirements preserved | Permission, audit, integration test, manual QA, and fixture strategy evidence remains reachable. | permission, audit, testing, route, production-readiness |
| fraud/payment, compliance, and production-readiness requirements preserved | Fraud screening, payment, remittance, compliance, insurance, privacy, rollback, observability, signoff, training, owner, stale data, and fixture contracts remain documented. | fraud/payment, compliance, permission, audit, testing, production-readiness |
| renumbering review | Once this final task is removed, `carriers.md` has no remaining numbered Carrier completion tasks. | route, audit, testing, production-readiness |

Completion decision: no remaining duplicate Carrier tasks were found after prior task completion. All repeated requirements are represented in completed production contracts and route docs. The only remaining checklist entry was this consolidation review, so completion removes it and leaves no open Carrier completion tasks.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-task-consolidation-check.ps1`.
