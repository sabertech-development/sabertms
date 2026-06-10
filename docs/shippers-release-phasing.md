# Shippers Release Phasing

## Scope

Define v1 required scope, v1 blockers, later hardening, and deferred scope for the Shippers tab. Identify which shipper features must ship before production. Link release phases to task numbers. Review release phase before implementation batches.

Shipper release phasing is represented in the frontend by `ShipperReleasePhasePolicy` and `ShipperReleasePhase`, checked by `shipper_release_phase_policies`, listed by `shipper_release_phases`, surfaced by `shipper_release_phase_rows`, production-gated by `shipper_release_phase_blocks_production`, and verified by `shipper_release_phasing_contract_defines_v1_blockers_hardening_deferred_and_task_links` plus `scripts/shippers-release-phasing-check.ps1`. This document is `docs/shippers-release-phasing.md`.

This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_release_phase_v1_required_scope` | Define v1 required scope and identify which shipper features must ship before production. | `shipper_release_phase_missing` | `shipper_release_phase_v1_required_reviewed` |
| `shipper_release_phase_v1_blockers` | Define v1 blockers that stop production release until resolved. | `shipper_release_phase_blocker_unresolved` | `shipper_release_phase_blocker_reviewed` |
| `shipper_release_phase_later_hardening` | Define later hardening that can ship after v1 without hiding unresolved blockers. | `shipper_release_phase_hardening_misclassified` | `shipper_release_phase_hardening_reviewed` |
| `shipper_release_phase_deferred_scope` | Define deferred scope that is explicitly accepted and revisited. | `shipper_release_phase_deferred_scope_unapproved` | `shipper_release_phase_deferred_scope_reviewed` |
| `shipper_release_phase_task_links` | Link release phases to task numbers so implementation batches stay sequenced. | `shipper_release_phase_task_link_missing` | `shipper_release_phase_task_linked` |
| `shipper_release_phase_batch_review` | Review release phase before implementation batches. | `shipper_release_phase_batch_review_missing` | `shipper_release_phase_batch_reviewed` |
| `shipper_release_phase_route_impact` | Document route impact for every release phase. | `shipper_release_phase_route_impact_missing` | `shipper_release_phase_route_impact_documented` |

Required fields are `phase_key`, `phase_label`, `scope_type`, `required_features`, `blocker_criteria`, `task_numbers`, `review_gate`, and `route_impact`.

## V1 Required Scope

V1 required scope must ship before production: shipper list, shipper detail, create and edit, linked customers, pickup locations, contacts, pickup rules, appointment rules, access rules, restricted instructions, commodity rules, packaging rules, document requirements, documents, load defaults, required reference rules, import, export, block and restore, archive and restore, duplicate review, merge, tasks, check-ins, load history, open loads, performance, detention analytics, missed pickups, risk flags, data quality, sandbox policy, customer overrides, carrier restrictions, facility safety and security, appointment scheduling, EDI/API tender intake mapping, API subscriptions, webhook delivery history, migration risk classification, route documentation, contract tests, permissions, audit, monitoring, manual QA, rollback readiness, privacy review, production signoff, and final production-ready definition.

## V1 Blockers

V1 blockers include failed tests, missing route documentation, broken authentication, missing company scope, permission bypass, weak CSRF, missing idempotency, cross-company exposure, unsafe migration, missing rollback path, restricted instruction leakage, credential leakage, broken pickup or access rules, duplicate merge corruption, missing audit evidence, failed smoke checks, missing monitoring owner, missing production signoff, placeholder data, and any workflow that mutates STLoads records outside an explicitly documented route.

## Later Hardening

Later hardening includes advanced shipper analytics, richer integration dashboards, expanded browser matrix, automation tuning, stale data automation, fixture refresh automation, advanced notification personalization, extended training assets, and noncritical support tooling. Later hardening must not hide unresolved v1 blockers or weaken auth, tenant isolation, permissions, redaction, audit, migration safety, rollback readiness, route docs, monitoring, smoke checks, pickup rules, EDI/API mapping, or STLoads boundary controls.

## Deferred Scope

Deferred scope includes optional provider expansion, future dedicated webhook APIs, enterprise-only automation, advanced analytics, and noncritical personalization that is not needed for the first production release. Deferred items require explicit acceptance and revisit notes before implementation batches skip the work.

## Task Links

Link release phases to task numbers through `task_numbers`. Current v1 required and blocker tasks include Task 1 release phasing, Task 2 owner labels, Task 3 risk labels, Task 4 dependency labels, Task 5 production signoff checklist, Task 6 manual QA script, Task 7 data dictionary, Task 8 observability dashboard, Task 9 rollback validation, Task 10 privacy and security review, Task 11 role acceptance criteria, and Task 16 final production-ready definition. Task links must be reviewed after `shippers.md` is renumbered.

## Batch Review

Review release phase before implementation batches. Batch review must record accepted scope, unresolved blockers, hardening items, deferred items, route impact, owner signoff, and accepted risk. A batch cannot start when it depends on unresolved v1 blockers.

## Route Inventory

Browser route coverage includes `/shippers`.

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Verification

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-release-phasing-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.

Local gate output is `Shippers release phasing contract passed.`
