# Shipper Production Signoff Checklist

## Scope

Shipper production signoff checklist records the required approvals before production release. Release documentation must show signoff status, accountable owner, reviewed date, evidence packet, affected route families, unresolved blockers, accepted residual risk, and explicit approve or block decision for each required approval.

Shipper production signoff is represented in the frontend by `ShipperProductionSignoffPolicy` and `ShipperProductionSignoffChecklistItem`, checked by `shipper_production_signoff_policies`, returned by `shipper_production_signoff_checklist`, blocked by `shipper_production_signoff_blocks_release`, surfaced by `shipper_production_signoff_rows`, and verified by `scripts/shippers-production-signoff-check.ps1`.

This task adds no backend route, browser route, API route, migration, IBM deployment route, STLoads mutation route, build step, commit, or git push.

Each `ShipperProductionSignoffChecklistItem` entry records `signoff_key`, `signoff_role`, `accountable_owner`, `required_when`, `required_evidence`, `stores_evidence`, `release_blocker`, and `route_impact`.

## Production Controls

| Control | Requirement | Stable error | Audit operation |
| --- | --- | --- | --- |
| `shipper_production_signoff_required_roles` | Require engineering, dispatch, customer operations, carrier operations, warehouse operations, compliance, QA, and DevOps signoff where applicable. | `shipper_production_signoff_missing` | `shipper_production_signoff_roles_reviewed` |
| `shipper_production_signoff_evidence_packet` | Include tests, route docs, migrations, smoke checks, monitoring, audit, permissions, EDI/API mapping, and rollback readiness. | `shipper_production_signoff_evidence_missing` | `shipper_production_signoff_evidence_recorded` |
| `shipper_production_signoff_evidence_store` | Store signoff evidence with owner, date, environment, route coverage, evidence links, blocker status, EDI/API mapping status, and accepted risk. | `shipper_production_signoff_store_missing` | `shipper_production_signoff_evidence_stored` |
| `shipper_production_signoff_release_block` | Block release when signoff is incomplete. | `shipper_production_signoff_incomplete` | `shipper_production_signoff_release_blocked` |
| `shipper_production_signoff_route_impact` | Document route impact for every production signoff role. | `shipper_production_signoff_route_impact_missing` | `shipper_production_signoff_route_impact_documented` |

## Required Signoffs

1. `engineering signoff`
   - Required for all Shipper production releases and every route, migration, route documentation, permission, audit, EDI/API mapping, source contract, or frontend workflow change.
   - Evidence includes tests, route docs, migrations, permissions, audit, EDI/API mapping, and rollback readiness.
   - Blocks release when tests, route docs, migration safety, permission coverage, audit evidence, EDI/API mapping evidence, or rollback readiness is missing.

2. `dispatch signoff`
   - Required when pickup rules, appointment rules, load defaults, required references, open loads, missed pickups, detention analytics, dispatch workflow, or load creation dependencies change.
   - Evidence includes pickup rules, load defaults, smoke checks, manual workflow evidence, route docs, audit, and rollback readiness.
   - Blocks release when pickup rules, appointment rules, load defaults, reference rules, dispatch workflow, route docs, audit, or rollback evidence is incomplete.

3. `customer operations signoff`
   - Required when shipper profile, linked customers, contacts, import, export, data quality, needs-review, duplicate review, merge, EDI/API mapping, or customer-facing workflow changes.
   - Evidence includes workflow evidence, EDI/API mapping, route docs, permissions, audit, smoke checks, and rollback readiness.
   - Blocks release when customer operations workflows, EDI/API mapping, import validation, export evidence, duplicate review, merge, audit, permission, or rollback evidence is incomplete.

4. `carrier operations signoff`
   - Required when facility handoff, access rules, restricted instructions, carrier-facing pickup behavior, geofences, check-ins, or pickup execution evidence changes.
   - Evidence includes access rules, restricted instructions, check-in workflow evidence, permissions, audit, route docs, and rollback readiness.
   - Blocks release when carrier-facing access rules, restricted instructions, geofences, check-ins, permission gates, audit, or rollback evidence is incomplete.

5. `warehouse operations signoff`
   - Required when pickup locations, geofences, access rules, commodity rules, packaging rules, document requirements, dock restrictions, or warehouse-facing workflow changes.
   - Evidence includes warehouse workflow evidence, access rules, document requirements, route docs, audit, permissions, and rollback readiness.
   - Blocks release when warehouse access, pickup location, geofence, commodity, packaging, document requirement, permission, audit, or rollback evidence is incomplete.

6. `compliance signoff`
   - Required when document requirements, documents, restricted instructions, commodity restrictions, block/restore, archive/restore, privacy-sensitive fields, or compliance evidence changes.
   - Evidence includes document requirements, document evidence, restricted field redaction, permissions, audit, route docs, and rollback readiness.
   - Blocks release when document requirements, restricted instructions, redaction, block/restore, archive/restore, audit, permission, or rollback evidence is incomplete.

7. `QA signoff`
   - Required for every Shipper production release and every browser, API, import, export, permission, smoke, regression, manual QA, route documentation, or no-demo-data change.
   - Evidence includes tests, manual QA, smoke checks, route docs, permissions, negative tests, and no demo data evidence.
   - Blocks release when tests, manual QA, smoke checks, permission negatives, route inventory, no-demo evidence, or unresolved defects are incomplete.

8. `DevOps signoff`
   - Required when deployment readiness, smoke checks, monitoring, alerting, rollback validation, runtime configuration, route latency, import/export volume, or production incident response changes.
   - Evidence includes smoke checks, monitoring, alert owners, rollback readiness, route docs, and runtime configuration evidence.
   - Blocks release when smoke checks, monitoring, alert ownership, rollback readiness, runtime configuration, or incident escalation evidence is incomplete.

## Evidence Store

Store signoff evidence in the release evidence packet. Each record must include signoff role, accountable owner, reviewed_at, environment, affected routes, command output or manual evidence, route documentation status, migration or rollback notes where applicable, smoke result, monitoring or alert evidence where applicable, audit and permission evidence, EDI/API mapping evidence where applicable, blocker disposition, accepted residual risk, and final decision.

## Release Rule

Block release when signoff is incomplete. A Shipper release is not production ready when any applicable signoff is missing, stale, lacks route evidence, lacks rollback readiness, lacks monitoring evidence, lacks permission or audit evidence, lacks EDI/API mapping evidence where applicable, lacks smoke or test evidence, or has unresolved blockers.

## Route Inventory

Browser route coverage includes `/shippers`.

API route coverage includes `GET /api/shippers`, `POST /api/shippers`, `GET /api/shippers/export`, `POST /api/shippers/import`, `POST /api/shippers/import/validate`, `GET /api/shippers/:id`, `PATCH /api/shippers/:id`, `GET /api/shippers/:id/locations`, `POST /api/shippers/:id/locations`, `PATCH /api/shippers/:id/locations/:location_id`, `GET /api/shippers/:id/geofences`, `PUT /api/shippers/:id/geofences`, `GET /api/shippers/:id/check-ins`, `POST /api/shippers/:id/check-ins`, `PATCH /api/shippers/:id/check-ins/:check_in_id`, `GET /api/shippers/:id/load-history`, `GET /api/shippers/:id/open-loads`, `GET /api/shippers/:id/performance`, `GET /api/shippers/:id/detention-analytics`, `GET /api/shippers/:id/missed-pickups`, `GET /api/shippers/:id/risk-flags`, `GET /api/shippers/:id/data-quality`, `GET /api/shippers/:id/block`, `POST /api/shippers/:id/block`, `POST /api/shippers/:id/block/restore`, `GET /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review`, `POST /api/shippers/:id/needs-review/complete`, `GET /api/shippers/:id/archive`, `POST /api/shippers/:id/archive`, `POST /api/shippers/:id/archive/restore`, `GET /api/shippers/:id/duplicate-candidates`, `POST /api/shippers/:id/duplicate-review`, `POST /api/shippers/:id/merge`, `GET /api/shippers/:id/tasks`, `POST /api/shippers/:id/tasks`, `GET /api/shippers/:id/pickup-rules`, `PUT /api/shippers/:id/pickup-rules`, `GET /api/shippers/:id/appointment-rules`, `PUT /api/shippers/:id/appointment-rules`, `GET /api/shippers/:id/access-rules`, `PUT /api/shippers/:id/access-rules`, `GET /api/shippers/:id/restricted-instructions`, `PUT /api/shippers/:id/restricted-instructions`, `GET /api/shippers/:id/commodity-rules`, `PUT /api/shippers/:id/commodity-rules`, `GET /api/shippers/:id/packaging-rules`, `PUT /api/shippers/:id/packaging-rules`, `GET /api/shippers/:id/document-requirements`, `PUT /api/shippers/:id/document-requirements`, `GET /api/shippers/:id/documents`, `PUT /api/shippers/:id/documents`, `GET /api/shippers/:id/load-defaults`, `PUT /api/shippers/:id/load-defaults`, `GET /api/shippers/:id/required-reference-rules`, `PUT /api/shippers/:id/required-reference-rules`, `GET /api/shippers/:id/contacts`, `POST /api/shippers/:id/contacts`, and `PATCH /api/shippers/:id/contacts/:contact_id`.

## Validation

Run `powershell -ExecutionPolicy Bypass -File scripts/shippers-production-signoff-check.ps1` to verify the source contract, `docs/shippers-production-signoff-checklist.md` documentation contract, signoff roles, evidence categories, release blockers, and route inventory remain aligned. Expected local gate output is `Shippers production signoff contract passed.`
