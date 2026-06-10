# Carrier Dependency Labels

## Scope

Record dependencies between migrations, API routes, frontend views, compliance verification, insurance verification, payment profile, documents, permissions, and monitoring. Carrier dependency labels are represented in the frontend by `CarrierDependencyLabelPolicy` and `CarrierDependencyLabel`, checked by `carrier_dependency_label_policies`, surfaced by `carrier_dependency_label_rows`, and verified by `scripts/carriers-dependency-labels-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_dependency_label_map` | Record dependencies between migrations, API routes, frontend views, compliance verification, insurance verification, payment profile, documents, permissions, and monitoring. | `carrier_dependency_label_missing` | `carrier_dependency_label_map_reviewed` |
| `carrier_dependency_label_prerequisite_block` | Block tasks whose prerequisites are incomplete. | `carrier_dependency_prerequisite_incomplete` | `carrier_dependency_prerequisite_block_recorded` |
| `carrier_dependency_label_implementation_sequence` | Use labels during implementation sequencing. | `carrier_dependency_sequence_violation` | `carrier_dependency_sequence_reviewed` |
| `carrier_dependency_label_map_current` | Keep dependency map current when task scope, route inventory, owners, risk labels, migrations, or production readiness evidence changes. | `carrier_dependency_map_stale` | `carrier_dependency_map_updated` |
| `carrier_dependency_label_route_impact` | Document route impact for every dependency label. | `carrier_dependency_route_impact_missing` | `carrier_dependency_route_impact_documented` |

## Dependency Map

1. `depends on: carrier migrations`
   - Applies before route use when carrier work reads or writes schema-backed state, indexes, backfills, tenant isolation, import/export metadata, or rollback-sensitive fields.
   - Blocks completion when schema, index, backfill, tenant isolation, migration risk, or rollback evidence is incomplete.

2. `depends on: carrier API routes`
   - Applies before frontend list, detail, inspector, mutation, import, export, and manual QA work can be marked production ready.
   - Blocks completion when route contracts, stable errors, audit operations, permission gates, CSRF, idempotency, or route docs are missing.

3. `depends on: carrier frontend views`
   - Applies before manual QA, operator acceptance, training notes, and production signoff.
   - Blocks completion when list, detail, performance, empty, loading, error, permission-denied, responsive, or inspector states are incomplete.

4. `depends on: compliance verification`
   - Applies before assignment eligibility, onboarding completion, block/restore, approval, and production signoff.
   - Blocks completion when authority, compliance hold, legal hold, identity verification, or assignment blocker evidence is missing.

5. `depends on: insurance verification`
   - Applies before hazmat readiness, assignment eligibility, onboarding completion, manual QA, and production signoff.
   - Blocks completion when insurance policy, coverage limit, expiration, verification state, insurance hold, or audit evidence is missing.

6. `depends on: carrier payment profile`
   - Applies before rates, claims, exports, settlement readiness, and production signoff.
   - Blocks completion when payment profile, remittance, factoring, banking verification, payment hold, financial redaction, or audit evidence is missing.

7. `depends on: carrier documents`
   - Applies before document-backed compliance, insurance, claims, onboarding, and manual QA work.
   - Blocks completion when document metadata, upload handling, virus scan status, restricted document permission, or audit evidence is missing.

8. `depends on: carrier permissions`
   - Applies before all carrier reads, mutations, exports, imports, restricted financial fields, restricted compliance fields, and browser controls.
   - Blocks completion when permission matrix, cross-company denial, restricted field redaction, CSRF, idempotency, or audit evidence is missing.

9. `depends on: carrier monitoring`
   - Applies before production signoff, rollback validation, manual QA evidence, and post-deploy smoke readiness.
   - Blocks completion when monitoring dashboard, alert owner, threshold, runbook link, slow route signal, or mutation failure signal is missing.

## Implementation Sequencing

Use labels during implementation sequencing. Migrations and rollback notes come before schema-backed route use. API route contracts come before frontend hydration. Permission gates come before restricted reads, writes, imports, and exports. Compliance and insurance verification come before assignment-facing readiness. Payment profile verification comes before financial exports, rates, claims, and settlement readiness. Document contracts come before document-backed compliance or claim work. Monitoring comes before production signoff.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Before production signoff, verify that every carrier task follows the dependency map. UI tasks must not be treated as production ready until the API prerequisites they read or mutate are implemented, documented, permissioned, and covered. Route work must not be treated as production ready until migration prerequisites and route documentation prerequisites are complete. Compliance, insurance, payment, document, permission, and monitoring work must not close while prerequisite evidence is incomplete.

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-dependency-labels-check.ps1` to verify the source contract, documentation contract, and route inventory remain aligned.
