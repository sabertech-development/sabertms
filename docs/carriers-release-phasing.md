# Carrier Release Phasing

## Scope

Define v1 required scope, v1 blockers, later hardening, and deferred scope for the Carriers tab. Carrier release phasing is represented in the frontend by `CarrierReleasePhasePolicy` and `CarrierReleasePhase`, checked by `carrier_release_phase_policies`, surfaced by `carrier_release_phase_rows`, and verified by `scripts/carriers-release-phasing-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_release_phase_v1_required_scope` | Define v1 required scope and identify which carrier features must ship before production. | `carrier_release_phase_missing` | `carrier_release_phase_v1_required_reviewed` |
| `carrier_release_phase_v1_blockers` | Define v1 blockers that stop production release until resolved. | `carrier_release_phase_blocker_unresolved` | `carrier_release_phase_blocker_reviewed` |
| `carrier_release_phase_later_hardening` | Define later hardening that can ship after v1 without hiding unresolved blockers. | `carrier_release_phase_hardening_misclassified` | `carrier_release_phase_hardening_reviewed` |
| `carrier_release_phase_deferred_scope` | Define deferred scope that is explicitly accepted and revisited. | `carrier_release_phase_deferred_scope_unapproved` | `carrier_release_phase_deferred_scope_reviewed` |
| `carrier_release_phase_task_links` | Link release phases to task numbers so implementation batches stay sequenced. | `carrier_release_phase_task_link_missing` | `carrier_release_phase_task_linked` |
| `carrier_release_phase_batch_review` | Review release phase before implementation batches. | `carrier_release_phase_batch_review_missing` | `carrier_release_phase_batch_reviewed` |
| `carrier_release_phase_route_impact` | Document route impact for every release phase. | `carrier_release_phase_route_impact_missing` | `carrier_release_phase_route_impact_documented` |

## V1 Required Scope

Identify which carrier features must ship before production.

V1 required scope must ship before production: carrier list, detail, create and edit, contacts, compliance, insurance, documents, lanes, rates, packet, onboarding, approval, block and restore, duplicate review, merge, tasks, claims, payment profile, fraud screening, identity verification, API subscriptions, webhook delivery history, export, route documentation, contract tests, migration risk classification, release blockers, manual QA, monitoring, production signoff, and rollback readiness.

## V1 Blockers

V1 blockers include failed tests, missing route documentation, broken authentication, missing company scope, permission bypass, weak CSRF, missing idempotency, cross-company exposure, unsafe migration, missing rollback path, payment redaction failure, compliance or insurance hold bypass, duplicate merge corruption, missing audit evidence, failed smoke checks, missing monitoring owner, missing production signoff, demo data, placeholder carrier rows, and any workflow that mutates STLoads records outside an explicitly documented route.

## Later Hardening

Later hardening includes advanced carrier analytics, provider replay tooling, expanded notification personalization, advanced score feedback, richer integration dashboards, extended browser matrix, optional provider expansion, and noncritical personalization. Later hardening must not hide unresolved v1 blockers or weaken auth, tenant isolation, permissions, redaction, audit, migration safety, rollback readiness, production smoke checks, or the STLoads record boundary.

## Deferred Scope

Deferred scope includes noncritical personalization, optional provider expansion, future dedicated webhook APIs, enterprise-only automation, and advanced analytics that are not needed for the first production release. Deferred items require explicit acceptance and revisit notes before implementation batches skip the work.

## Task Links

Link release phases to task numbers through `task_numbers`. Current v1 required and blocker tasks include release phasing, owner labels, risk labels, dependency labels, production signoff checklist, manual QA script, final production-ready definition, data dictionary, observability, rollback validation, and related route documentation tasks. Task links must be reviewed after `carriers.md` is renumbered.

## Batch Review

Review release phase before implementation batches. Batch review must record accepted scope, unresolved blockers, hardening items, deferred items, route impact, owner signoff, and any accepted risk. A batch cannot start when it depends on unresolved v1 blockers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-release-phasing-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
