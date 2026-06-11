# Shipper Dependency Labels

## Scope

Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring. Shipper dependency labels are represented in the frontend by `ShipperDependencyLabelPolicy` and `ShipperDependencyLabel`, checked by `shipper_dependency_label_policies`, returned by `shipper_dependency_labels`, blocked by `shipper_dependency_label_blocks_completion`, surfaced by `shipper_dependency_label_rows`, and verified by `scripts/shippers-dependency-labels-check.ps1`.

This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

Each `ShipperDependencyLabel` entry records `dependency_key`, `dependency_label`, `dependency_category`, `prerequisite_scope`, `dependent_scope`, `blocked_when`, `sequencing_rule`, `owner_label`, `review_trigger`, and `route_impact`.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_dependency_label_map` | Record dependencies between migrations, API routes, frontend views, pickup rules, access rules, document requirements, load defaults, EDI/API mapping, permissions, and monitoring. | `shipper_dependency_label_missing` | `shipper_dependency_label_map_reviewed` |
| `shipper_dependency_label_prerequisite_block` | Block tasks whose prerequisites are incomplete. | `shipper_dependency_prerequisite_incomplete` | `shipper_dependency_prerequisite_block_recorded` |
| `shipper_dependency_label_implementation_sequence` | Use labels during implementation sequencing. | `shipper_dependency_sequence_violation` | `shipper_dependency_sequence_reviewed` |
| `shipper_dependency_label_map_current` | Keep dependency map current when route inventory, task scope, owner labels, risk labels, release phases, migrations, or production readiness evidence changes. | `shipper_dependency_map_stale` | `shipper_dependency_map_updated` |
| `shipper_dependency_label_route_impact` | Document route impact for every dependency label. | `shipper_dependency_route_impact_missing` | `shipper_dependency_route_impact_documented` |

## Dependency Map

1. `depends on: shipper migrations`
   - Applies before route use when Shipper work reads or writes schema-backed state, indexes, backfills, tenant isolation, import/export metadata, or rollback-sensitive fields.
   - Blocks completion when schema, index, backfill, tenant isolation, migration risk, or rollback evidence is incomplete.

2. `depends on: shipper API routes`
   - Applies before frontend list, detail, inspector, mutation, import, export, and manual QA work can be marked production ready.
   - Blocks completion when route contracts, stable errors, audit operations, permission gates, CSRF, idempotency, or route docs are missing.

3. `depends on: shipper frontend views`
   - Applies before manual QA, operator acceptance, training notes, and production signoff.
   - Blocks completion when list, detail, empty, loading, error, permission-denied, responsive, or inspector states are incomplete.

4. `depends on: pickup rules`
   - Applies before load creation, dispatch workflow, manual QA, appointment handling, and production signoff.
   - Blocks completion when pickup rule contracts, dispatch workflow evidence, load default interaction, or negative tests are missing.

5. `depends on: access rules`
   - Applies before warehouse workflow, carrier operations, pickup execution, and manual QA.
   - Blocks completion when access rule, geofence, restricted entrance, or carrier handoff evidence is missing.

6. `depends on: document requirements`
   - Applies before pickup readiness, compliance review, manual QA, and production signoff.
   - Blocks completion when document requirement contracts, permission gates, audit evidence, or restricted document handling are missing.

7. `depends on: load defaults`
   - Applies before new-load workflow, EDI/API tender intake, dispatch workflow, and manual QA.
   - Blocks completion when load default contracts, reference rules, pickup-rule interaction, or load creation evidence is missing.

8. `depends on: EDI/API mapping`
   - Applies before tender intake, import validation, load creation, and data quality review.
   - Blocks completion when mapping contracts, sandbox tender fixtures, cross-company mapping negative tests, or review routing evidence are missing.

9. `depends on: shipper permissions`
   - Applies before all shipper reads, mutations, exports, imports, restricted instruction sections, and browser controls.
   - Blocks completion when permission matrix, cross-company denial, restricted field redaction, CSRF, idempotency, or audit evidence is missing.

10. `depends on: shipper monitoring`
   - Applies before production signoff, rollback validation, manual QA evidence, and post-deploy smoke readiness.
   - Blocks completion when monitoring dashboard, alert owner, threshold, runbook link, slow route signal, or mutation failure signal is missing.

## Implementation Sequencing

Use labels during implementation sequencing. Migrations and rollback notes come before schema-backed route use. API route contracts come before frontend hydration. Permission gates come before restricted reads, writes, imports, and exports. Pickup rules, access rules, document requirements, and load defaults come before load-creation or dispatch-facing readiness. EDI/API mapping comes before tender intake or cross-company mapping work. Monitoring comes before production signoff.

Keep dependency map current whenever route inventory, task scope, owner labels, risk labels, release phases, migrations, or production readiness evidence changes.

## Route Inventory

Browser route coverage includes `/shippers`.

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Before production signoff, verify that every Shipper task follows the dependency map. UI tasks must not be treated as production ready until the API prerequisites they read or mutate are implemented, documented, permissioned, and covered. Route work must not be treated as production ready until migration prerequisites and route documentation prerequisites are complete. Pickup rule, access rule, document requirement, load default, EDI/API mapping, permission, and monitoring work must not close while prerequisite evidence is incomplete.

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-dependency-labels-check.ps1` to verify the source contract, `docs/shippers-dependency-labels.md` documentation contract, and route inventory remain aligned. Expected local gate output is `Shippers dependency labels contract passed.`
