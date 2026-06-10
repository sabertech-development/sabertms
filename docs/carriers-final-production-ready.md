# Carrier Final Definition Of Production Ready

## Scope

Carrier final definition of production ready is the release gate for the Carriers tab. It defines the complete production-ready checklist for the Carriers tab and requires current evidence before any carrier workflow is considered production ready.

The final definition is represented in the frontend by `CarrierProductionReadyPolicy` and `CarrierProductionReadyChecklistItem`, checked by `carrier_production_ready_policies`, surfaced by `carrier_production_ready_rows`, and verified by `scripts/carriers-production-ready-check.ps1`.

This task adds no backend route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `carrier_production_ready_complete_checklist` | Define the complete production-ready checklist for the Carriers tab. | `carrier_production_ready_checklist_incomplete` | `carrier_production_ready_checklist_reviewed` |
| `carrier_production_ready_required_evidence` | Include implemented routes, tests, migrations, route docs, permissions, audit, monitoring, rollback, fraud/payment review, privacy review, QA, signoff, and no demo data. | `carrier_production_ready_evidence_missing` | `carrier_production_ready_evidence_recorded` |
| `carrier_production_ready_release_block` | Block production release until every required item is complete. | `carrier_production_ready_release_blocked` | `carrier_production_ready_release_block_recorded` |
| `carrier_production_ready_final_signoff_store` | Store final signoff evidence. | `carrier_production_ready_signoff_missing` | `carrier_production_ready_final_signoff_stored` |
| `carrier_production_ready_route_impact` | Document route impact for every production-ready checklist item. | `carrier_production_ready_route_impact_missing` | `carrier_production_ready_route_impact_documented` |

## Required Checklist

1. `implemented routes`
   - Evidence: browser routes, API routes, route inventory, stable errors, and route ownership.
   - Acceptance: all carrier browser and API routes in `apiroutes.md` are implemented or explicitly governed by documented source contracts with no hidden route surface.
   - Release blocker: missing, undocumented, unowned, unstable, or absent carrier routes block release.

2. `tests and QA`
   - Evidence: tests, contract checks, manual QA, smoke checks, negative tests, desktop evidence, and mobile evidence.
   - Acceptance: automated checks, manual QA scenarios, smoke checks, negative permission checks, desktop checks, and mobile checks have current passing or accepted-blocker evidence.
   - Release blocker: failed or missing tests, smoke checks, manual QA, negative tests, desktop evidence, mobile evidence, or defect disposition block release.

3. `migrations and rollback`
   - Evidence: migrations, rollback, forward-fix notes, tenant isolation, restore evidence, and schema compatibility.
   - Acceptance: migration manifest, rollback or forward-fix path, tenant isolation proof, restore or compatibility evidence, and route impact are current.
   - Release blocker: incomplete migration safety, rollback readiness, restore evidence, tenant isolation, schema compatibility, or affected-route evidence blocks release.

4. `permissions, audit, and privacy`
   - Evidence: permissions, audit, privacy review, field redaction, cross-company denial, CSRF, and idempotency.
   - Acceptance: permission matrix, restricted-field redaction, cross-company denial, CSRF/idempotency, audit evidence, and privacy review are complete for protected reads, mutations, imports, exports, and restricted fields.
   - Release blocker: incomplete permission gates, audit events, privacy review, restricted-field redaction, cross-company denial, CSRF, or idempotency evidence blocks release.

5. `monitoring and observability`
   - Evidence: monitoring, alerts, runbook, slow route signals, mutation failures, import failures, and export failures.
   - Acceptance: carrier dashboards, alert owners, thresholds, runbook links, slow route signals, mutation failure signals, import failures, and export failures are documented and reviewed.
   - Release blocker: missing monitoring dashboard, alert ownership, thresholds, runbook, slow route signal, mutation failure signal, import failure signal, or export failure signal blocks release.

6. `fraud/payment review`
   - Evidence: fraud review, payment review, banking verification, factoring verification, rate redaction, and claim amount redaction.
   - Acceptance: fraud screening, identity verification, payment profile, banking/remittance/factoring verification, rate redaction, and claim amount redaction are reviewed before release.
   - Release blocker: incomplete fraud risk, identity verification, payment profile, banking verification, factoring, rate redaction, claim amount redaction, or accepted risk evidence blocks release.

7. `operations and signoff`
   - Evidence: signoff, owner labels, risk labels, dependency labels, production signoff, release blockers, and no demo data.
   - Acceptance: engineering, operations, compliance, accounting, claims, carrier sales, QA, and DevOps signoffs are current, release blockers are closed or accepted, dependency/risk/owner labels are current, and no demo data is present.
   - Release blocker: missing required signoff, owner label, risk label, dependency label, blocker disposition, no-demo evidence, or final go/no-go evidence blocks release.

## Final Signoff Evidence

Store final signoff evidence in the release evidence packet. Each record must include readiness area, owner label, reviewed_at, environment, affected routes, evidence links, command output or manual evidence, route documentation status, rollback notes where applicable, monitoring links where applicable, privacy and fraud/payment review where applicable, no-demo confirmation, unresolved blockers, accepted residual risk, and approve or block decision.

## Release Rule

Block production release until every required item is complete. The Carriers tab is not production ready when any checklist item is missing, stale, failed, lacks route impact, lacks owner signoff, lacks final signoff evidence, lacks privacy review, lacks fraud/payment review, contains demo data, or has unresolved release blockers.

## Route Inventory

Browser route coverage includes `/carriers`, `/carriers/:carrier_id`, and `/carriers/:carrier_id/performance`.

API route coverage includes `GET /api/carriers`, `GET /api/carriers/export`, `POST /api/carriers`, `POST /api/carriers/import`, `POST /api/carriers/import/validate`, `GET /api/carriers/:id`, `PATCH /api/carriers/:id`, `GET /api/carriers/:id/contacts`, `POST /api/carriers/:id/contacts`, `PATCH /api/carriers/:id/contacts/:contact_id`, `GET /api/carriers/:id/documents`, `POST /api/carriers/:id/documents`, `GET /api/carriers/:id/compliance`, `PUT /api/carriers/:id/compliance`, `GET /api/carriers/:id/insurance`, `PUT /api/carriers/:id/insurance`, `GET /api/carriers/:id/authority`, `PUT /api/carriers/:id/authority`, `GET /api/carriers/:id/lanes`, `POST /api/carriers/:id/lanes`, `PATCH /api/carriers/:id/lanes/:lane_id`, `GET /api/carriers/:id/performance`, `GET /api/carriers/:id/rates`, `PUT /api/carriers/:id/rates`, `GET /api/carriers/:id/packet`, `PUT /api/carriers/:id/packet`, `GET /api/carriers/:id/onboarding`, `POST /api/carriers/:id/onboarding/actions`, `GET /api/carriers/:id/approval`, `POST /api/carriers/:id/approval`, `GET /api/carriers/:id/block`, `POST /api/carriers/:id/block`, `POST /api/carriers/:id/block/restore`, `POST /api/carriers/:id/restore`, `GET /api/carriers/:id/load-history`, `GET /api/carriers/:id/tender-history`, `GET /api/carriers/:id/communication-history`, `GET /api/carriers/:id/tasks`, `POST /api/carriers/:id/tasks`, `GET /api/carriers/:id/duplicate-candidates`, `POST /api/carriers/:id/duplicate-review`, `POST /api/carriers/:id/merge`, `GET /api/carriers/:id/claims-incidents`, and `PUT /api/carriers/:id/claims-incidents`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/carriers-production-ready-check.ps1` to verify the source contract, documentation contract, production-ready evidence, release blockers, final signoff evidence, and route inventory remain aligned.
